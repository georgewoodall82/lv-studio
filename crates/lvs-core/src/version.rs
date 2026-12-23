//! Version comparison for update checks.

/// Whether `latest` is a newer version than `current`.
///
/// Accepts tags with or without a leading `v` (`v0.7.0`, `0.7.1`, `0.7.0-rc1`).
/// Numeric components are compared left to right, missing components count as 0,
/// and a pre-release (`-rc1`) sorts before the matching final release.
pub fn is_newer_version(current: &str, latest: &str) -> bool {
    fn parse(s: &str) -> (Vec<u64>, Option<Vec<String>>) {
        let s = s.trim();
        let s = s.strip_prefix(['v', 'V']).unwrap_or(s);
        let s = s.split('+').next().unwrap_or(s);
        let (core, pre) = match s.split_once('-') {
            Some((c, p)) => (c, Some(p)),
            None => (s, None),
        };
        let nums = core
            .split('.')
            .map(|part| part.trim().parse::<u64>().unwrap_or(0))
            .collect();
        let pre = pre.filter(|p| !p.is_empty()).map(|p| p.split('.').map(|x| x.to_string()).collect());
        (nums, pre)
    }

    fn cmp_pre(a: &[String], b: &[String]) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        for (x, y) in a.iter().zip(b) {
            let ord = match (x.parse::<u64>(), y.parse::<u64>()) {
                (Ok(nx), Ok(ny)) => nx.cmp(&ny),
                (Ok(_), Err(_)) => Ordering::Less,
                (Err(_), Ok(_)) => Ordering::Greater,
                (Err(_), Err(_)) => x.cmp(y),
            };
            if ord != Ordering::Equal {
                return ord;
            }
        }
        a.len().cmp(&b.len())
    }

    let (cur_nums, cur_pre) = parse(current);
    let (new_nums, new_pre) = parse(latest);
    let len = cur_nums.len().max(new_nums.len());
    for i in 0..len {
        let a = cur_nums.get(i).copied().unwrap_or(0);
        let b = new_nums.get(i).copied().unwrap_or(0);
        if a != b {
            return b > a;
        }
    }
    match (cur_pre.as_deref(), new_pre.as_deref()) {
        (Some(c), Some(n)) => cmp_pre(n, c) == std::cmp::Ordering::Greater,
        (None, Some(_)) => false,
        (Some(_), None) => true,
        (None, None) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::is_newer_version;

    #[test]
    fn version_ordering() {
        assert!(is_newer_version("0.6.3", "v0.7.0"));
        assert!(is_newer_version("0.6.3", "0.6.4"));
        assert!(is_newer_version("0.6.3", "0.6.3.1"));
        assert!(is_newer_version("0.6.3", "0.7"));
        assert!(is_newer_version("0.9.9", "v1.0"));
        assert!(!is_newer_version("0.6.3", "0.6.3"));
        assert!(!is_newer_version("0.6.3", "0.6.3.0"));
        assert!(!is_newer_version("0.6.3", "0.6.2"));
        assert!(!is_newer_version("0.6.3", "v0.6"));
        assert!(!is_newer_version("0.6.3", ""));
        assert!(!is_newer_version("0.7.0", "0.7.0-rc1"));
        assert!(is_newer_version("0.7.0-rc1", "0.7.0"));
        assert!(is_newer_version("0.7.0-rc1", "0.7.0-rc2"));
        assert!(is_newer_version("0.7.0-2", "0.7.0-10"));
        assert!(!is_newer_version("0.7.0-rc2", "0.7.0-rc1"));
    }
}
