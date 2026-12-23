//! Human-readable Markdown reference for the `.qui` declarative UI language.

struct ParamDoc {
    name: &'static str,
    kind: &'static str,
    description: &'static str,
}

struct ComponentDoc {
    keyword: &'static str,
    summary: &'static str,
    syntax: &'static str,
    mandatory: &'static [ParamDoc],
    optional: &'static [ParamDoc],
    rust: &'static [&'static str],
}

const TITLE: ComponentDoc = ComponentDoc {
    keyword: "title",
    summary: "Right-aligned heading shown in a menu or submenu.",
    syntax: "title <id> \"text\"",
    mandatory: &[ParamDoc { name: "id", kind: "identifier", description: "Unique component id." },
                ParamDoc { name: "text", kind: "string", description: "Heading text." }],
    optional: &[],
    rust: &["Non-interactive text; not exposed as a Rust value."],
};

const LABEL: ComponentDoc = ComponentDoc {
    keyword: "label",
    summary: "Non-selectable descriptive text.",
    syntax: "label <id> \"text\"",
    mandatory: &[ParamDoc { name: "id", kind: "identifier", description: "Unique component id." },
                ParamDoc { name: "text", kind: "string", description: "Text to display." }],
    optional: &[],
    rust: &["Non-interactive text; not exposed as a Rust value."],
};

const ACTION: ComponentDoc = ComponentDoc {
    keyword: "action",
    summary: "Selectable menu row that runs a Rust callback or opens a submenu.",
    syntax: "action <id> \"label\" [to=<menu>]",
    mandatory: &[ParamDoc { name: "id", kind: "identifier", description: "Unique component id; also names the callback." },
                ParamDoc { name: "label", kind: "string", description: "Row label on the left." }],
    optional: &[ParamDoc { name: "to", kind: "menu name", description: "If present, opens this menu as a submenu and shows the submenu dot plus a back dot on the submenu." }],
    rust: &[
        "Callback: `on_<id>_triggered(|| ...)` / `callback <id>_triggered()`.",
        "Submenu navigation is handled by `menu-requested` in the template; `<id>_triggered` still fires.",
        "Activated by swiping right or pressing Right Arrow; emits the good sound.",
    ],
};

const TOGGLE: ComponentDoc = ComponentDoc {
    keyword: "toggle",
    summary: "Boolean switch row showing ON/OFF on the right.",
    syntax: "toggle <id> \"label\" [value=true|false]",
    mandatory: &[ParamDoc { name: "id", kind: "identifier", description: "Unique component id." },
                ParamDoc { name: "label", kind: "string", description: "Row label." }],
    optional: &[ParamDoc { name: "value", kind: "bool", description: "Initial state; default false." }],
    rust: &[
        "Property: `<id>_checked: bool` (`set_<id>_checked` / `get_<id>_checked`).",
        "Callback: `on_<id>_toggled(bool)`.",
    ],
};

const SLIDER: ComponentDoc = ComponentDoc {
    keyword: "slider",
    summary: "Numeric slider row. Good/right action enters a focused slider edit view; hold+drag up/down or Up/Down keys change the value, left/bad exits.",
    syntax: "slider <id> \"label\" [min=0] [max=100] [step=1] [value=min]",
    mandatory: &[ParamDoc { name: "id", kind: "identifier", description: "Unique component id." },
                ParamDoc { name: "label", kind: "string", description: "Row label." }],
    optional: &[
        ParamDoc { name: "min", kind: "number", description: "Minimum value; default 0." },
        ParamDoc { name: "max", kind: "number", description: "Maximum value; default 100. Must be greater than min." },
        ParamDoc { name: "step", kind: "number", description: "Increment per step; default 1, must be positive." },
        ParamDoc { name: "value", kind: "number", description: "Initial value; default min, must be between min and max." },
    ],
    rust: &[
        "Property: `<id>_value: float` (`set_<id>_value` / `get_<id>_value`).",
        "Callback: `on_<id>_changed(float)`.",
        "Edit view shows only the active slider; swipe up increases, down decreases; reversing drag works without lifting.",
    ],
};

const PROGRESS: ComponentDoc = ComponentDoc {
    keyword: "progress",
    summary: "Non-selectable progress bar with label, numeric value and optional unit.",
    syntax: "progress <id> \"label\" [min=0] [max=100] [value=min] [unit=\"\"]",
    mandatory: &[ParamDoc { name: "id", kind: "identifier", description: "Unique component id." },
                ParamDoc { name: "label", kind: "string", description: "Row label." }],
    optional: &[
        ParamDoc { name: "min", kind: "number", description: "Minimum value; default 0." },
        ParamDoc { name: "max", kind: "number", description: "Maximum value; default 100, greater than min." },
        ParamDoc { name: "value", kind: "number", description: "Displayed value; default min." },
        ParamDoc { name: "unit", kind: "string", description: "Suffix shown after the value, e.g. `%`; default empty." },
    ],
    rust: &[
        "Property: `<id>_value: float` (`set_<id>_value` / `get_<id>_value`).",
        "Display-only: no callback; update from Rust or smart-home logic whenever needed.",
    ],
};

const INPUT: ComponentDoc = ComponentDoc {
    keyword: "input",
    summary: "Editable single-line text field. Selected inputs can invert colors or show their configured border/underline.",
    syntax: "input <id> \"label\" [placeholder=\"\"] [value=\"\"] [style=underlined|bordered|none] [max-length=128] [invert-on-selected=true|false]",
    mandatory: &[ParamDoc { name: "id", kind: "identifier", description: "Unique component id." },
                ParamDoc { name: "label", kind: "string", description: "Field label above the input." }],
    optional: &[
        ParamDoc { name: "placeholder", kind: "string", description: "Hint shown when empty; default empty." },
        ParamDoc { name: "value", kind: "string", description: "Initial text; default empty; must not exceed max-length." },
        ParamDoc { name: "style", kind: "enum", description: "`underlined` (default), `bordered`, or `none`. Decoration is shown only when selected." },
        ParamDoc { name: "max-length", kind: "positive int", description: "Maximum character count; default 128; edits are truncated in Rust hook." },
        ParamDoc { name: "invert-on-selected", kind: "bool", description: "Invert background/text colors when selected; default false. Underscore alias `invert_on_selected` is accepted." },
    ],
    rust: &[
        "Property: `<id>_text: string` (`set_<id>_text` / `get_<id>_text`).",
        "Callback: `on_<id>_edited(string)` fired for user edits.",
        "Focusing places the cursor at the end of existing text.",
    ],
};

const TEXTAREA: ComponentDoc = ComponentDoc {
    keyword: "textarea",
    summary: "Editable multi-line text field with the same value flow as `input`.",
    syntax: "textarea <id> \"label\" [placeholder=\"\"] [value=\"\"] [style=underlined|bordered|none] [max-length=128] [invert-on-selected=true|false]",
    mandatory: &[ParamDoc { name: "id", kind: "identifier", description: "Unique component id." },
                ParamDoc { name: "label", kind: "string", description: "Field label." }],
    optional: &[
        ParamDoc { name: "placeholder", kind: "string", description: "Hint shown when empty." },
        ParamDoc { name: "value", kind: "string", description: "Initial text; must not exceed max-length." },
        ParamDoc { name: "style", kind: "enum", description: "`underlined` (default), `bordered`, or `none`; shown when selected." },
        ParamDoc { name: "max-length", kind: "positive int", description: "Maximum character count; default 128." },
        ParamDoc { name: "invert-on-selected", kind: "bool", description: "Invert colors when selected; default false." },
    ],
    rust: &[
        "Property: `<id>_text: string`.",
        "Callback: `on_<id>_edited(string)`.",
        "Wraps words; cursor starts at the end when focused.",
    ],
};

const NUMBER: ComponentDoc = ComponentDoc {
    keyword: "number",
    summary: "Single-line numeric text field; requests the Sailfish numeric keyboard.",
    syntax: "number <id> \"label\" [value=\"0\"] [max-length=128] [style=underlined|bordered|none] [invert-on-selected=true|false]",
    mandatory: &[ParamDoc { name: "id", kind: "identifier", description: "Unique component id." },
                ParamDoc { name: "label", kind: "string", description: "Field label." }],
    optional: &[
        ParamDoc { name: "value", kind: "digit string", description: "Initial digits only; default `0`." },
        ParamDoc { name: "max-length", kind: "positive int", description: "Maximum digit count; default 128." },
        ParamDoc { name: "style", kind: "enum", description: "`underlined` (default), `bordered`, or `none`; shown when selected." },
        ParamDoc { name: "invert-on-selected", kind: "bool", description: "Invert colors when selected; default false." },
    ],
    rust: &[
        "Property: `<id>_text: string` (digits).",
        "Callback: `on_<id>_edited(string)`.",
        "Backend sends Maliit numeric contentType/hints; max-length truncation is enforced in Rust.",
    ],
};

const CHOICE: ComponentDoc = ComponentDoc {
    keyword: "choice",
    summary: "Single-choice picker row. Opens a focused picker overlay; right selects, left cancels. Generates a Rust enum.",
    syntax: "choice <id> \"label\" options=\"A,B,C\" [value=0]",
    mandatory: &[ParamDoc { name: "id", kind: "identifier", description: "Unique component id." },
                ParamDoc { name: "label", kind: "string", description: "Row label." },
                ParamDoc { name: "options", kind: "comma-separated strings", description: "Non-empty unique option labels." }],
    optional: &[ParamDoc { name: "value", kind: "int index", description: "Initial option index, zero-based; default 0." }],
    rust: &[
        "Property: `<id>_value: int` (`set_<id>_value` / `get_<id>_value`).",
        "Callback: `on_<id>_changed(int)`.",
        "Generated enum type (PascalCase of id) with `as_value()`, `from_value(int)`, `label()`, `INITIAL`; helpers `set_<id>_choice(Enum)` and `<id>_choice() -> Option<Enum>`.",
        "Row shows the current option text on the right before the dot.",
    ],
};

const MULTI: ComponentDoc = ComponentDoc {
    keyword: "multi",
    summary: "Multi-choice picker. Opens a toggle list; right toggles the highlighted option, left closes. Generates a Rust bool-field struct.",
    syntax: "multi <id> \"label\" options=\"A,B,C\" [value=\"0,2\"]",
    mandatory: &[ParamDoc { name: "id", kind: "identifier", description: "Unique component id." },
                ParamDoc { name: "label", kind: "string", description: "Row label." },
                ParamDoc { name: "options", kind: "comma-separated strings", description: "Non-empty unique option labels." }],
    optional: &[ParamDoc { name: "value", kind: "comma-separated indices", description: "Initially checked option indices; default none." }],
    rust: &[
        "Properties: `<id>_0_checked`, `<id>_1_checked`, ...: bool.",
        "Callback: `on_<id>_changed()` (no arguments).",
        "Generated struct (PascalCase of id) with bool fields, `OPTION_LABELS`, `from_flags([bool; N])`, `flags()`; helpers `set_<id>_flags(Struct)` and `<id>_flags() -> Struct`.",
        "Row shows `<selected>/<total>` on the right before the dot.",
    ],
};

const TIME: ComponentDoc = ComponentDoc {
    keyword: "time",
    summary: "24-hour time picker row. Opens a focused picker: Up/Down or drag adjusts the active field, Right switches hour/minute, Left closes.",
    syntax: "time <id> \"label\" [value=\"HH:MM\"]",
    mandatory: &[ParamDoc { name: "id", kind: "identifier", description: "Unique component id." },
                ParamDoc { name: "label", kind: "string", description: "Row label." }],
    optional: &[ParamDoc { name: "value", kind: "HH:MM", description: "Initial 24-hour time, 00:00..23:59; default 00:00." }],
    rust: &[
        "Properties: `<id>_hour: int`, `<id>_minute: int`.",
        "Callback: `on_<id>_changed(int hour, int minute)`.",
        "Generated `TimeValue { hour, minute }`; helpers `set_<id>_time(TimeValue)` and `<id>_time() -> TimeValue`.",
        "Row shows HH:MM on the right before the dot.",
    ],
};

const DATE: ComponentDoc = ComponentDoc {
    keyword: "date",
    summary: "Date picker row. Opens a focused picker: Up/Down or drag adjusts year/month/day (clamped incl. leap years), Right switches field, Left closes.",
    syntax: "date <id> \"label\" [value=\"YYYY-MM-DD\"]",
    mandatory: &[ParamDoc { name: "id", kind: "identifier", description: "Unique component id." },
                ParamDoc { name: "label", kind: "string", description: "Row label." }],
    optional: &[ParamDoc { name: "value", kind: "YYYY-MM-DD", description: "Initial date, years 1900..2100; default 2000-01-01." }],
    rust: &[
        "Properties: `<id>_year`, `<id>_month`, `<id>_day`: int.",
        "Callback: `on_<id>_changed(int year, int month, int day)`.",
        "Generated `DateValue { year, month, day }`; helpers `set_<id>_date(DateValue)` and `<id>_date() -> DateValue`.",
        "Row shows YYYY-MM-DD on the right before the dot.",
    ],
};

const COLOR: ComponentDoc = ComponentDoc {
    keyword: "color",
    summary: "RGB color picker row. Opens a focused picker with swatch: Up/Down or drag adjusts R/G/B, Right switches channel, Left closes.",
    syntax: "color <id> \"label\" [value=\"#RRGGBB\"]",
    mandatory: &[ParamDoc { name: "id", kind: "identifier", description: "Unique component id." },
                ParamDoc { name: "label", kind: "string", description: "Row label." }],
    optional: &[ParamDoc { name: "value", kind: "#RRGGBB", description: "Initial hex color; default #000000." }],
    rust: &[
        "Properties: `<id>_red`, `<id>_green`, `<id>_blue`: int (0..255).",
        "Callback: `on_<id>_changed(int red, int green, int blue)`.",
        "Generated `ColorValue { red, green, blue }`; helpers `set_<id>_color(ColorValue)` and `<id>_color() -> ColorValue`.",
        "Row shows the current color as a larger swatch dot at the right.",
    ],
};

const COMPONENTS: &[&ComponentDoc] = &[
    &TITLE, &LABEL, &ACTION, &TOGGLE, &SLIDER, &PROGRESS, &INPUT, &TEXTAREA,
    &NUMBER, &CHOICE, &MULTI, &TIME, &DATE, &COLOR,
];

const STRUCTURE: &[(&str, &str)] = &[
    ("include <path>", "Top-level include merges menus from another `.qui` file; indented include inside a menu inserts a reusable item fragment. Paths are relative to the including file; cycles are rejected."),
    ("root <menu>", "Selects the starting menu. If omitted, `main` is used, or the first menu if there is only one."),
    ("menu <name>", "Starts a menu block. Following item lines belong to it until another top-level `menu`/`root` or top-level `include`."),
    ("$version", "Anywhere in a string, replaced at build time with the application/RPM version (`CARGO_PKG_VERSION`)."),
];

/// Render the Markdown reference for all `.qui` components.
pub fn render_markdown_documentation() -> String {
    let mut out = String::new();
    out.push_str("# Quick UI `.qui` Component Reference\n\n");
    out.push_str("Quick UI is a swipe-first, monochrome menu framework for Sailfish OS and PC. ");
    out.push_str("UI screens are written in `.qui` files using plain lines with no curly braces. ");
    out.push_str("The compiler validates declarations at build time and generates typed Rust bindings.\n\n");

    out.push_str("## Components\n\n");
    out.push_str("| Component | Description |\n|---|---|\n");
    for doc in COMPONENTS {
        out.push_str(&format!("| `{}` | {} |\n", doc.keyword, doc.summary));
    }
    out.push('\n');

    out.push_str("## Language structure and common conventions\n\n");
    for (syntax, description) in STRUCTURE {
        out.push_str(&format!("- `{syntax}` — {description}\n"));
    }
    out.push_str("- Every component starts with a mandatory `<id>` (unique ASCII identifier). ");
    out.push_str("It generates the Rust property and callback names (`<id>_...`).\n");
    out.push_str("- Optional boolean properties are written `true`/`false`; string values are quoted with `\"...\"`.\n");
    out.push_str("- `invert-on-selected` (alias `invert_on_selected`) applies to `input`, `textarea`, and `number`.\n");
    out.push_str("- Input `style` decoration is visible only while the field is selected.\n\n");

    out.push_str("## Component details\n\n");
    for doc in COMPONENTS {
        out.push_str(&format!("### `{}`\n\n{}\n\n", doc.keyword, doc.summary));
        out.push_str(&format!("**Syntax**\n\n```text\n{}\n```\n\n", doc.syntax));
        out.push_str("**Mandatory parameters**\n\n");
        out.push_str("| Parameter | Type | Description |\n|---|---|---|\n");
        for param in doc.mandatory {
            out.push_str(&format!("| `{}` | {} | {} |\n", param.name, param.kind, param.description));
        }
        out.push('\n');
        out.push_str("**Optional parameters**\n\n");
        if doc.optional.is_empty() {
            out.push_str("None.\n\n");
        } else {
            out.push_str("| Parameter | Type | Description |\n|---|---|---|\n");
            for param in doc.optional {
                out.push_str(&format!("| `{}` | {} | {} |\n", param.name, param.kind, param.description));
            }
            out.push('\n');
        }
        out.push_str("**Generated Rust access**\n\n");
        for line in doc.rust {
            out.push_str(&format!("- {line}\n"));
        }
        out.push('\n');
    }

    out.push_str("## Example screen\n\n");
    out.push_str("```text\n");
    out.push_str("# ui/screens/main.qui\ninclude ../menus/about.qui\n\nroot main\n\nmenu main\n");
    out.push_str("  title heading \"Quick UI\"\n");
    out.push_str("  label hint \"Swipe up/down to select · right to activate · left to cancel\"\n");
    out.push_str("  toggle invert \"Invert colors\" value=false\n");
    out.push_str("  slider volume \"Volume\" min=0 max=100 step=5 value=30\n");
    out.push_str("  input name \"Name\" placeholder=\"Type your name\" max-length=24 style=none invert-on-selected=true\n");
    out.push_str("  time alarm \"Alarm\" value=\"07:30\"\n");
    out.push_str("  date birthday \"Birthday\" value=\"1990-06-15\"\n");
    out.push_str("  color accent \"Accent color\" value=\"#3a7bd5\"\n");
    out.push_str("  action about \"About\" to=about\n");
    out.push_str("  action quit \"Quit\"\n");
    out.push_str("```\n");
    out
}


const ANSI_RESET: &str = "\x1b[0m";
const ANSI_BOLD: &str = "\x1b[1m";
const ANSI_CYAN: &str = "\x1b[36m";
const ANSI_GREEN: &str = "\x1b[32m";
const ANSI_YELLOW: &str = "\x1b[33m";
const ANSI_UNDERLINE: &str = "\x1b[4m";
const TERMINAL_WIDTH: usize = 88;

fn style_inline(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let mut code = false;
    let mut bold = false;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '`' {
            code = !code;
            out.push_str(if code { ANSI_CYAN } else { ANSI_RESET });
            i += 1;
            continue;
        }
        if ch == '*' && chars.get(i + 1) == Some(&'*') {
            bold = !bold;
            out.push_str(if bold { ANSI_BOLD } else { ANSI_RESET });
            i += 2;
            continue;
        }
        out.push(ch);
        i += 1;
    }
    if code || bold {
        out.push_str(ANSI_RESET);
    }
    out
}

fn write_wrapped(out: &mut String, text: &str, indent: &str, bullet: bool) {
    let first_prefix = if bullet { "  • ".to_string() } else { indent.to_string() };
    let continuation_prefix = if bullet { "    ".to_string() } else { indent.to_string() };
    let width = TERMINAL_WIDTH.saturating_sub(first_prefix.len()).max(20);
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let visible_len = current.chars().filter(|c| *c != '`' && *c != '*').count();
        let word_len = word.chars().filter(|c| *c != '`' && *c != '*').count();
        if !current.is_empty() && visible_len + 1 + word_len > width {
            lines.push(current);
            current = String::new();
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    for (index, line) in lines.iter().enumerate() {
        if index == 0 {
            out.push_str(&first_prefix);
        } else {
            out.push('\n');
            out.push_str(&continuation_prefix);
        }
        out.push_str(&style_inline(line));
    }
    out.push('\n');
}

/// Render the component reference as ANSI-styled text for terminal display.
pub fn render_terminal_documentation() -> String {
    let mut out = String::new();
    out.push_str(&format!("\n{ANSI_BOLD}{ANSI_CYAN}Quick UI .qui Component Reference{ANSI_RESET}\n\n"));
    write_wrapped(
        &mut out,
        "Quick UI is a swipe-first, monochrome menu framework for Sailfish OS and PC. UI screens are written in .qui files using plain lines with no curly braces. The compiler validates declarations at build time and generates typed Rust bindings.",
        "",
        false,
    );
    out.push('\n');
    out.push_str(&format!("{ANSI_BOLD}{ANSI_GREEN}Components{ANSI_RESET}\n\n"));
    for doc in COMPONENTS {
        let line = format!("**{}** — {}", doc.keyword, doc.summary);
        write_wrapped(&mut out, &line, "", true);
    }
    out.push('\n');
    out.push_str(&format!("{ANSI_BOLD}{ANSI_GREEN}Language structure and common conventions{ANSI_RESET}\n\n"));
    for (syntax, description) in STRUCTURE {
        let line = format!("`{}` — {}", syntax, description);
        write_wrapped(&mut out, &line, "", true);
    }
    for line in [
        "Every component starts with a mandatory <id> (unique ASCII identifier). It generates the Rust property and callback names (<id>_...).",
        "Optional boolean properties are written true/false; string values are quoted with \"...\".",
        "invert-on-selected (alias invert_on_selected) applies to input, textarea, and number.",
        "Input style decoration is visible only while the field is selected.",
    ] {
        write_wrapped(&mut out, line, "", true);
    }
    out.push('\n');
    out.push_str(&format!("{ANSI_BOLD}{ANSI_GREEN}Component details{ANSI_RESET}\n"));
    for doc in COMPONENTS {
        out.push('\n');
        out.push_str(&format!(
            "{ANSI_BOLD}{ANSI_UNDERLINE}{ANSI_YELLOW}{}{ANSI_RESET}\n\n",
            doc.keyword
        ));
        write_wrapped(&mut out, doc.summary, "  ", false);
        out.push('\n');
        out.push_str(&format!("{ANSI_BOLD}Syntax{ANSI_RESET}\n"));
        out.push_str(&format!("  {ANSI_CYAN}{}{ANSI_RESET}\n\n", doc.syntax));
        out.push_str(&format!("{ANSI_BOLD}Mandatory parameters{ANSI_RESET}\n"));
        for param in doc.mandatory {
            let line = format!("**{}** ({}) — {}", param.name, param.kind, param.description);
            write_wrapped(&mut out, &line, "", true);
        }
        out.push_str(&format!("{ANSI_BOLD}Optional parameters{ANSI_RESET}\n"));
        if doc.optional.is_empty() {
            out.push_str("  None.\n");
        } else {
            for param in doc.optional {
                let line = format!("**{}** ({}) — {}", param.name, param.kind, param.description);
                write_wrapped(&mut out, &line, "", true);
            }
        }
        out.push_str(&format!("{ANSI_BOLD}Rust access{ANSI_RESET}\n"));
        for line in doc.rust {
            write_wrapped(&mut out, line, "", true);
        }
    }
    out.push('\n');
    out.push_str(&format!("{ANSI_BOLD}{ANSI_GREEN}Example screen{ANSI_RESET}\n\n"));
    out.push_str(&format!("{ANSI_CYAN}"));
    out.push_str("# ui/screens/main.qui\ninclude ../menus/about.qui\n\nroot main\n\nmenu main\n");
    out.push_str("  title heading \"Quick UI\"\n");
    out.push_str("  label hint \"Swipe up/down to select · right to activate · left to cancel\"\n");
    out.push_str("  toggle invert \"Invert colors\" value=false\n");
    out.push_str("  slider volume \"Volume\" min=0 max=100 step=5 value=30\n");
    out.push_str("  input name \"Name\" placeholder=\"Type your name\" max-length=24 style=none invert-on-selected=true\n");
    out.push_str("  time alarm \"Alarm\" value=\"07:30\"\n");
    out.push_str("  date birthday \"Birthday\" value=\"1990-06-15\"\n");
    out.push_str("  color accent \"Accent color\" value=\"#3a7bd5\"\n");
    out.push_str("  action about \"About\" to=about\n");
    out.push_str("  action quit \"Quit\"\n");
    out.push_str(ANSI_RESET);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_all_documented_components() {
        let markdown = render_markdown_documentation();
        assert!(markdown.starts_with("# Quick UI"));
        assert!(markdown.contains("## Components"));
        assert!(markdown.contains("## Component details"));
        for doc in COMPONENTS {
            assert!(markdown.contains(&format!("### `{}`", doc.keyword)), "missing {}", doc.keyword);
            assert!(markdown.contains("**Mandatory parameters**"));
            assert!(markdown.contains("**Optional parameters**"));
        }
        assert!(markdown.contains("| `invert-on-selected` |"));
    }

    #[test]
    fn renders_ansi_terminal_docs() {
        let text = render_terminal_documentation();
        assert!(text.contains("Quick UI .qui Component Reference"));
        assert!(text.contains(ANSI_BOLD));
        assert!(text.contains("slider"));
        assert!(!text.contains("### `slider`"));
    }
}
