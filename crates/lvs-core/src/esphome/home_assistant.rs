//! Home Assistant owns the remote value. A refresh never schedules a write.
//! Only local variable actions and LVGL change callbacks enter local_edit.
use super::*;

pub(super) fn test(code: String) -> Y {
    m(vec![("lambda", Y::Blk(code))])
}

pub(super) fn branch(condition: Y, yes: Vec<Y>, no: Vec<Y>) -> Y {
    let mut body = vec![("condition", condition), ("then", Y::L(yes))];
    if !no.is_empty() {
        body.push(("else", Y::L(no)));
    }
    m(vec![("if", m(body))])
}

fn connected() -> Y {
    m(vec![("api.connected", m(vec![("state_subscription_only", Y::P("true".into()))]))])
}

fn run(id: String) -> Y {
    m(vec![("script.execute", Y::P(id))])
}

fn action(action: &str, entity: &str) -> Y {
    m(vec![("homeassistant.action", m(vec![
        ("action", Y::P(action.into())),
        ("data", m(vec![("entity_id", Y::S(entity.into()))])),
    ]))])
}

impl Gen<'_> {
    pub(super) fn local_edit(&self, name: &str, code: String) -> Vec<Y> {
        let prefix = &self.prog.prefix;
        let mut actions = vec![act(code)];
        let mut allow = format!("id({prefix}_ready_{name})");
        if self.binds.contains_key(name) {
            let refresh = format!("{prefix}_update_{name}");
            // Some controls notify synchronously when their value is set in code.
            allow.push_str(&format!(" && !id({refresh}).is_running()"));
            actions.push(run(refresh));
        }
        let Some(link) = self.links.get(name) else { return actions };
        if link.write {
            actions.push(run(format!("{prefix}_send_{name}")));
        }
        vec![branch(test(format!("return {allow};")), actions, vec![])]
    }

    pub(super) fn home_assistant(&self, top: &mut Vec<(String, Y)>, globals: &mut Vec<Y>, scripts: &mut Vec<Y>) {
        if self.links.is_empty() {
            return;
        }
        let prefix = &self.prog.prefix;
        let mut imports = BTreeMap::<&str, Vec<Y>>::new();
        let mut disconnect = vec![];
        for (&name, h) in &self.links {
            let text = self.var_kind(name) == "string";
            let binary = !text && h.on_off();
            let value = self.global_id(name);
            let ready = format!("{prefix}_ready_{name}");
            let source = format!("{prefix}_source_{name}");
            let send = format!("{prefix}_send_{name}");
            globals.push(m(vec![
                ("id", Y::P(ready.clone())),
                ("type", Y::P("bool".into())),
                ("restore_value", Y::P("no".into())),
                ("initial_value", Y::S("false".into())),
            ]));
            let mut inbound = vec![];
            let mut offline = vec![];
            if h.write {
                let stop = m(vec![("script.stop", Y::P(send.clone()))]);
                inbound.push(stop.clone());
                offline.push(stop);
                let mut on_off = false;
                let call = if let Some((on, off)) = h.on_off_actions() {
                    on_off = true;
                    let on = action(on, &h.entity);
                    let off = action(off, &h.entity);
                    branch(test(format!("return id({value}) != 0;")), vec![on], vec![off])
                } else if let Some((action, field)) = h.write_action() {
                    m(vec![("homeassistant.action", m(vec![
                        ("action", Y::P(action.into())),
                        ("data", m(vec![
                            ("entity_id", Y::S(h.entity.clone())),
                            (field, Y::Lam(format!("return std::to_string(id({value}));"))),
                        ])),
                    ]))])
                } else {
                    panic!("validated Home Assistant binding")
                };
                // Never replay a stale edit after a disconnect or a newer incoming value.
                let changed = if binary {
                    test(format!("return id({ready}) && id({value}) != (id({source}).state ? 1 : 0);"))
                } else {
                    test(format!("return id({ready}) && id({value}) != lroundf(id({source}).state);"))
                };
                let condition = m(vec![("and", Y::L(vec![connected(), changed]))]);
                // On/off links send straight away. Numeric writes keep a short delay so dragging
                // and repeated +/- presses are coalesced into one action.
                let mut then = Vec::new();
                if !on_off {
                    then.push(m(vec![("delay", Y::P("450ms".into()))]));
                }
                then.push(branch(condition, vec![call], vec![]));
                scripts.push(m(vec![
                    ("id", Y::P(send)),
                    ("mode", Y::P("restart".into())),
                    ("then", Y::L(then)),
                ]));
            }

            let platform = if binary {
                "binary_sensor"
            } else if text {
                "text_sensor"
            } else {
                "sensor"
            };
            if binary {
                inbound.push(act(format!("id({ready}) = true;\nid({value}) = x ? 1 : 0;")));
            } else {
                let (valid, converted) = if text {
                    (r#"!x.empty() && x != "unknown" && x != "unavailable" && x != "None""#, "x")
                } else {
                    ("std::isfinite(x) && x >= -2147483648.0f && x < 2147483648.0f", "lroundf(x)")
                };
                inbound.push(act(format!("id({ready}) = {valid};\nif (id({ready})) id({value}) = {converted};")));
            }
            offline.push(act(format!("id({ready}) = false;")));
            if self.binds.contains_key(name) {
                let refresh = run(format!("{prefix}_update_{name}"));
                inbound.push(refresh.clone());
                offline.push(refresh);
            }
            disconnect.extend(offline);
            let mut config = vec![
                ("platform", Y::P("homeassistant".into())),
                ("id", Y::P(source)),
                ("internal", Y::P("true".into())),
                ("entity_id", Y::S(h.entity.clone())),
            ];
            if !h.attribute.is_empty() {
                config.push(("attribute", Y::S(h.attribute.clone())));
            }
            if binary {
                // Fire on_state when HA sends the current state on boot/connect so the
                // panel shows it even when the value is the same as the default.
                config.push(("trigger_on_initial_state", Y::P("true".into())));
                config.push(("on_state", m(vec![("then", Y::L(inbound))])));
            } else {
                config.push(("on_value", Y::L(inbound)));
            }
            imports.entry(platform).or_default().push(m(config));
        }
        for (key, sensors) in imports {
            top.push((key.into(), Y::L(sensors)));
        }
        // Disconnecting the log viewer should not mark a connected panel offline.
        let offline = branch(m(vec![("not", connected())]), disconnect, vec![]);
        top.push(("api".into(), m(vec![("on_client_disconnected", Y::L(vec![offline]))])));
    }
}
