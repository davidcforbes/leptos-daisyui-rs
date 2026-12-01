use super::*;

#[test]
fn layout_tab_tabindex_respects_disabled() {
    use super::component::layout_tab_tabindex;

    assert_eq!(
        layout_tab_tabindex(false),
        0,
        "ldui-uevn: enabled tab focus"
    );
    assert_eq!(
        layout_tab_tabindex(true),
        -1,
        "ldui-uevn: disabled tab focus"
    );
}

#[test]
fn tab_aria_selected_prefers_controlled_selection() {
    use super::component::tab_aria_selected;

    for (controlled, active, expected) in [
        (None, false, "false"),
        (None, true, "true"),
        (Some(false), false, "false"),
        (Some(false), true, "false"),
        (Some(true), false, "true"),
        (Some(true), true, "true"),
    ] {
        assert_eq!(
            tab_aria_selected(controlled, active),
            expected,
            "ldui-uevn: aria-selected mapping for {controlled:?}, active={active}"
        );
    }
}

fn component_body(source: &str, name: &str) -> String {
    let signature = format!("pub fn {name}(");
    let (_, body) = source
        .split_once(&signature)
        .unwrap_or_else(|| panic!("ldui-uevn: missing {name} component"));
    let (body, _) = body
        .split_once("\n}")
        .unwrap_or_else(|| panic!("ldui-uevn: missing {name} closing brace"));
    body.lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn tab_markup_preserves_classes_roles_and_active_binding() {
    let source = include_str!("component.rs").replace("\r\n", "\n");
    for (name, base_class, role) in [("Tab", "tab", "tab"), ("Tabs", "tabs", "tablist")] {
        let body = component_body(&source, name);
        let (_, class_merge) = body
            .split_once("merge_classes!(")
            .unwrap_or_else(|| panic!("ldui-uevn: {name} lost its class merge"));
        assert!(
            class_merge
                .trim_start()
                .starts_with(&format!("\"{base_class}\",")),
            "ldui-uevn: {name} class merge must start with literal {base_class}"
        );
        assert!(
            body.lines()
                .any(|line| line.trim() == format!("role=\"{role}\"")),
            "ldui-uevn: {name} must emit unconditional role={role}"
        );
        assert!(
            !body.contains(&format!("context.map(|_| \"{role}\")")),
            "ldui-uevn: {name} role must not depend on TabSet context"
        );
    }
    let tab = component_body(&source, "Tab");
    assert!(
        tab.contains("class:tab-active=move ||"),
        "ldui-uevn: Tab lost its reactive tab-active class binding"
    );
}

#[test]
fn tabset_context_is_scoped_to_children() {
    let source = include_str!("component.rs").replace("\r\n", "\n");
    let tabset = component_body(&source, "TabSet");
    assert!(
        !tabset.contains("provide_context("),
        "ldui-uevn: TabSet must not provide context on the parent owner"
    );
    let (_, provider) = tabset
        .split_once("<Provider value=context>")
        .expect("ldui-uevn: TabSet needs a scoped Provider");
    let (provider, _) = provider
        .split_once("</Provider>")
        .expect("ldui-uevn: TabSet Provider must close");
    assert!(
        provider.contains("{children()}"),
        "ldui-uevn: TabSet children must be built inside Provider"
    );
}

fn inline_source_tokens(source: &str) -> Vec<Vec<&str>> {
    source
        .lines()
        .filter_map(|line| {
            let (_, classes) = line.split_once("@source inline(\"")?;
            let (classes, _) = classes.split_once("\")")?;
            Some(classes.split_whitespace().collect())
        })
        .collect()
}

#[test]
fn demo_stylesheet_keeps_tab_class_tokens() {
    let stylesheet =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/demo/input.css"))
            .expect("ldui-uevn: demo/input.css must be readable at test runtime");
    let entries = inline_source_tokens(&stylesheet);
    let tabs = entries
        .iter()
        .find(|tokens| tokens.contains(&"tabs"))
        .expect("ldui-uevn: demo stylesheet lost its tabs @source inline entry");
    for required in [
        "tabs",
        "tab",
        "tab-active",
        "tab-disabled",
        "tabs-box",
        "tabs-border",
        "tabs-lift",
    ] {
        assert!(
            tabs.contains(&required),
            "ldui-uevn: demo tabs @source inline entry is missing exact token {required}"
        );
    }
}

#[test]
fn tabs_documentation_lists_all_emitted_class_tokens() {
    let source = include_str!("component.rs").replace("\r\n", "\n");
    let (_, docs) = source
        .split_once("/// # Tabs Component\n")
        .expect("ldui-uevn: Tabs documentation must exist");
    let (docs, _) = docs
        .split_once("#[component]")
        .expect("ldui-uevn: Tabs documentation must precede its component");
    let entries = inline_source_tokens(docs);
    assert_eq!(
        entries.len(),
        1,
        "ldui-uevn: Tabs needs one CSS source entry"
    );
    let tokens = &entries[0];
    for required in [
        "tab",
        "tabs",
        "tab-content",
        "tab-active",
        "tab-disabled",
        "min-w-0",
        "max-w-full",
        "flex-nowrap",
        "overflow-x-auto",
        "overscroll-x-contain",
        "max-h-full",
        "flex-col",
        "overflow-y-auto",
        "shrink-0",
        "focus-visible:outline",
        "focus-visible:outline-2",
        "focus-visible:outline-offset-[-2px]",
        "focus-visible:outline-primary",
        "forced-colors:focus-visible:outline-[Highlight]",
        TabSize::Xs.as_str(),
        TabSize::Sm.as_str(),
        TabSize::Md.as_str(),
        TabSize::Lg.as_str(),
        TabSize::Xl.as_str(),
        TabVariant::Default.as_str(),
        TabVariant::Boxed.as_str(),
        TabVariant::Border.as_str(),
        TabVariant::Lift.as_str(),
        TabPlacement::Top.as_str(),
        TabPlacement::Bottom.as_str(),
    ] {
        if !required.is_empty() {
            assert!(
                tokens.contains(&required),
                "ldui-uevn: Tabs documentation is missing exact class token {required}"
            );
        }
    }
}

// TabSize tests
#[test]
fn test_tab_size_default() {
    let size = TabSize::default();
    assert_eq!(size.as_str(), "tabs-md");
}

#[test]
fn test_tab_size_xs() {
    assert_eq!(TabSize::Xs.as_str(), "tabs-xs");
}

#[test]
fn test_tab_size_sm() {
    assert_eq!(TabSize::Sm.as_str(), "tabs-sm");
}

#[test]
fn test_tab_size_md() {
    assert_eq!(TabSize::Md.as_str(), "tabs-md");
}

#[test]
fn test_tab_size_lg() {
    assert_eq!(TabSize::Lg.as_str(), "tabs-lg");
}

#[test]
fn test_tab_size_xl() {
    assert_eq!(TabSize::Xl.as_str(), "tabs-xl");
}

#[test]
fn test_tab_size_clone() {
    let s1 = TabSize::Lg;
    let s2 = s1.clone();
    assert_eq!(s1.as_str(), s2.as_str());
}

#[test]
fn test_tab_size_debug() {
    let size = TabSize::Xl;
    assert!(format!("{:?}", size).contains("Xl"));
}

// TabVariant tests
#[test]
fn test_tab_variant_default() {
    let variant = TabVariant::default();
    assert_eq!(variant.as_str(), "");
}

#[test]
fn test_tab_variant_boxed() {
    assert_eq!(TabVariant::Boxed.as_str(), "tabs-box");
}

#[test]
fn test_tab_variant_border() {
    assert_eq!(TabVariant::Border.as_str(), "tabs-border");
}

#[test]
fn test_tab_variant_lift() {
    assert_eq!(TabVariant::Lift.as_str(), "tabs-lift");
}

#[test]
fn test_tab_variant_clone() {
    let v1 = TabVariant::Boxed;
    let v2 = v1.clone();
    assert_eq!(v1.as_str(), v2.as_str());
}

#[test]
fn test_tab_variant_debug() {
    let variant = TabVariant::Lift;
    assert!(format!("{:?}", variant).contains("Lift"));
}

// TabPlacement tests
#[test]
fn test_tab_placement_default() {
    let placement = TabPlacement::default();
    assert_eq!(placement.as_str(), "tabs-top");
}

#[test]
fn test_tab_placement_top() {
    assert_eq!(TabPlacement::Top.as_str(), "tabs-top");
}

#[test]
fn test_tab_placement_bottom() {
    assert_eq!(TabPlacement::Bottom.as_str(), "tabs-bottom");
}

#[test]
fn test_tab_placement_clone() {
    let p1 = TabPlacement::Bottom;
    let p2 = p1.clone();
    assert_eq!(p1.as_str(), p2.as_str());
}

#[test]
fn test_tab_placement_debug() {
    let placement = TabPlacement::Bottom;
    assert!(format!("{:?}", placement).contains("Bottom"));
}

#[test]
fn test_all_tab_sizes_return_valid_classes() {
    let variants = vec![
        (TabSize::Xs, "tabs-xs"),
        (TabSize::Sm, "tabs-sm"),
        (TabSize::Md, "tabs-md"),
        (TabSize::Lg, "tabs-lg"),
        (TabSize::Xl, "tabs-xl"),
    ];
    for (variant, expected) in variants {
        assert_eq!(variant.as_str(), expected);
    }
}

#[test]
fn test_all_tab_variants_return_valid_classes() {
    let variants = vec![
        (TabVariant::Default, ""),
        (TabVariant::Boxed, "tabs-box"),
        (TabVariant::Border, "tabs-border"),
        (TabVariant::Lift, "tabs-lift"),
    ];
    for (variant, expected) in variants {
        assert_eq!(variant.as_str(), expected);
    }
}

#[test]
fn test_all_tab_placements_return_valid_classes() {
    let variants = vec![
        (TabPlacement::Top, "tabs-top"),
        (TabPlacement::Bottom, "tabs-bottom"),
    ];
    for (variant, expected) in variants {
        assert_eq!(variant.as_str(), expected);
    }
}

#[test]
fn controlled_tab_orientation_exposes_aria_values() {
    assert_eq!(TabOrientation::Horizontal.as_str(), "horizontal");
    assert_eq!(TabOrientation::Vertical.as_str(), "vertical");
    assert_eq!(TabOrientation::default(), TabOrientation::Horizontal);
}

#[test]
fn controlled_tab_dom_ids_are_collision_safe_for_stable_keys() {
    use super::component::{tab_dom_id, tab_panel_dom_id};

    assert_eq!(
        tab_dom_id("account", "overview"),
        "account-tab-6f76657276696577"
    );
    assert_eq!(
        tab_panel_dom_id("account", "overview"),
        "account-panel-6f76657276696577"
    );
    assert_ne!(tab_dom_id("account", "a/b"), tab_dom_id("account", "a-b"));
}

#[test]
fn controlled_tab_navigation_wraps_and_skips_disabled_items() {
    use super::component::{TabMove, next_enabled_tab};

    let disabled = [false, true, false, false];
    assert_eq!(next_enabled_tab(Some(0), &disabled, TabMove::Next), Some(2));
    assert_eq!(next_enabled_tab(Some(3), &disabled, TabMove::Next), Some(0));
    assert_eq!(
        next_enabled_tab(Some(0), &disabled, TabMove::Previous),
        Some(3)
    );
    assert_eq!(next_enabled_tab(None, &disabled, TabMove::Home), Some(0));
    assert_eq!(next_enabled_tab(None, &disabled, TabMove::End), Some(3));
    assert_eq!(next_enabled_tab(None, &[true, true], TabMove::Next), None);
}
