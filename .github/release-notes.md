## LV Studio 0.6.0

- Themes and components can be exported and imported between projects now. In Project ▸ LVGL theme, Export theme… saves a `.lvtheme` file with the theme, its shared styles and the fonts/images they use (untick Include shared styles to just export the theme), and Import theme… loads one into another project.
- The Components tab has an Import component… button now, and right-clicking a component gives Export component…. A `.lvcomp` file carries the widget tree plus the shared styles, variables, animations and assets it uses, so you can drop it in another project and instantiate it from the Components tab.
- Fonts and images are embedded in both files so they're a single portable file to share. If a name clashes with something already in the project it gets renamed (and references updated) instead of overwriting yours, and both imports are a single undo step.
- MCP has `export_theme`, `export_component`, `import_theme` and `import_component` tools too.
- Keyboard links inside component instances now get their text area and focus state in generated C.
- Thanks to @ageurtse for the suggestion!
