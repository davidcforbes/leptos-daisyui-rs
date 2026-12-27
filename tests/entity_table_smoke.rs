//! Targeted browser proof for the typed client-snapshot list architecture.

mod common;

use common::{
    assert_no_browser_errors, assert_not_truncated, begin_browser_error_capture, body_font_family,
    click, drag_horizontal, force_desktop_hover_media, harness_at, move_pointer_to_svg_fraction,
    oracle, shift_click, shift_enter, wait_for_selector,
};
use ldui_audit::{Ceiling, ShadowSpec, family};
use pixelproof_web::{Key, ViewportSize};
use serde_json::{Value, json};
use std::time::Duration;

/// `EXEMPT_CLOSEST` from `audit/src/drift.js`, read from the rule's own
/// source so a browser guard mirroring the rule cannot disagree with it.
fn audit_exempt_closest() -> String {
    let source = include_str!("../audit/src/drift.js");
    let line = source
        .lines()
        .find(|line| line.trim_start().starts_with("const EXEMPT_CLOSEST"))
        .expect("drift.js declares EXEMPT_CLOSEST");
    line.split('\'')
        .nth(1)
        .expect("EXEMPT_CLOSEST is a single-quoted string")
        .to_owned()
}

async fn eval_json(harness: &pixelproof_web::Harness, expression: &str) -> Value {
    harness
        .page()
        .evaluate(expression)
        .await
        .unwrap_or_else(|error| panic!("evaluate `{expression}`: {error}"))
        .into_value()
        .unwrap_or_else(|error| panic!("JSON value for `{expression}`: {error}"))
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires release demo server (cargo xtask test-client-snapshot)"]
async fn shared_entity_headers_keep_keyboard_focus_readable() {
    let harness = harness_at("/components/client-snapshot-list").await;
    begin_browser_error_capture(&harness).await;
    let before = oracle(&harness).await;
    common::table_header_focus::check(
        &harness,
        "[data-entity-sort-column='client']",
        "entity-left",
    )
    .await;
    assert_eq!(
        oracle(&harness).await["state"],
        before["state"],
        "focus and hover must not change controlled state"
    );
    harness.press_key_sequence(&[Key::Enter]).await.unwrap();
    common::table_header_focus::wait_sort(
        &harness,
        "[data-entity-sort-column='client']",
        json!("ascending"),
    )
    .await;
    assert_eq!(
        common::table_header_focus::measure(&harness, "[data-entity-sort-column='client']").await["sort"],
        "ascending"
    );
    common::table_header_focus::check(
        &harness,
        "[data-entity-sort-column='client']",
        "entity-sorted",
    )
    .await;
    assert_entity_projection_matches_wide_dom(&harness, "focused header sorted model").await;
    harness.press_key_sequence(&[Key::Space]).await.unwrap();
    common::table_header_focus::wait_sort(
        &harness,
        "[data-entity-sort-column='client']",
        json!("descending"),
    )
    .await;
    assert_eq!(
        common::table_header_focus::measure(&harness, "[data-entity-sort-column='client']").await["sort"],
        "descending",
        "Space must cause exactly one sort transition"
    );
    assert_entity_projection_matches_wide_dom(&harness, "Space-sorted model").await;
    click(&harness, "[data-entity-sort-column='client']").await;
    assert_eq!(
        common::table_header_focus::measure(&harness, "[data-entity-sort-column='client']").await["sort"],
        Value::Null,
        "click must restore system order exactly once"
    );
    harness
        .navigate("/components/entity-table-presentation?pp-freeze=1")
        .await
        .unwrap();
    wait_for_selector(&harness, "[data-entity-sort-column='number']").await;
    common::table_header_focus::check(
        &harness,
        "[data-entity-sort-column='number']",
        "entity-right",
    )
    .await;
    harness
        .set_viewport(ViewportSize::new(1440, 900))
        .await
        .unwrap();
    common::table_header_focus::check(
        &harness,
        "[data-entity-sort-column='number']",
        "entity-right-desktop-resize",
    )
    .await;
    assert_no_browser_errors(&harness, "shared header focus").await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn office_status_chip_and_wrapped_summary_remain_reactive() {
    let harness = harness_at("/components/office-select-regressions").await;
    wait_for_selector(&harness, "[data-kpi-status-chip='Behind']").await;
    begin_browser_error_capture(&harness).await;
    click(&harness, "[data-testid='chip-update']").await;
    wait_for_selector(&harness, "[data-kpi-status-chip='Needs review']").await;
    assert_eq!(
        eval_json(
            &harness,
            "document.querySelectorAll('[data-kpi-status-chip]').length"
        )
        .await,
        json!(1)
    );
    harness
        .set_viewport(ViewportSize::new(390, 844))
        .await
        .unwrap();
    let chip_bounds = eval_json(
        &harness,
        r#"(() => {
        const chip = document.querySelector('[data-kpi-status-chip]');
        const card = chip.closest('[data-kpi-card]');
        const c = card.getBoundingClientRect(), b = chip.getBoundingClientRect();
        return {inside: b.left >= c.left && b.right <= c.right && b.bottom <= c.bottom,
            fits: chip.scrollWidth <= chip.clientWidth, cardWidth: c.width, chipWidth: b.width};
    })()"#,
    )
    .await;
    assert_eq!(
        chip_bounds["inside"], true,
        "status chip escapes a narrow card: {chip_bounds}"
    );
    assert_eq!(
        chip_bounds["fits"], true,
        "status chip text is clipped: {chip_bounds}"
    );
    let title_bounds = eval_json(&harness, r#"(() => {
        const chip = document.querySelector('[data-kpi-status-chip]');
        const title = chip.parentElement.querySelector('span');
        return {text: title.textContent, width: title.clientWidth,
            scrollWidth: title.scrollWidth, height: title.clientHeight, scrollHeight: title.scrollHeight};
    })()"#).await;
    assert_eq!(title_bounds["text"], "Weekly hires");
    assert!(
        title_bounds["scrollWidth"].as_f64().unwrap() <= title_bounds["width"].as_f64().unwrap()
            && title_bounds["scrollHeight"].as_f64().unwrap()
                <= title_bounds["height"].as_f64().unwrap(),
        "a status chip must not squeeze a short KPI label into clipped letters: {title_bounds}"
    );
    let title_control = eval_json(&harness, r#"(() => {
        const chip = document.querySelector('[data-kpi-status-chip]');
        const row = chip.parentElement;
        const title = row.querySelector('span');
        const rowStyle = row.getAttribute('style');
        const chipStyle = chip.getAttribute('style');
        const clipped = () => title.scrollWidth > title.clientWidth || title.scrollHeight > title.clientHeight;
        row.style.flexWrap = 'nowrap';
        chip.style.flexShrink = '0';
        const caught = clipped();
        if (rowStyle === null) row.removeAttribute('style'); else row.setAttribute('style', rowStyle);
        if (chipStyle === null) chip.removeAttribute('style'); else chip.setAttribute('style', chipStyle);
        return {caught, restored: !clipped()};
    })()"#).await;
    assert_eq!(
        title_control["caught"], true,
        "title-squeeze negative control was not detected: {title_control}"
    );
    assert_eq!(
        title_control["restored"], true,
        "title-squeeze negative control did not restore cleanly: {title_control}"
    );
    let chip_contrast = eval_json(&harness, r#"(async () => {
        const chip = document.querySelector('[data-kpi-status-chip]');
        const root = document.documentElement;
        const originalTheme = root.getAttribute('data-theme');
        const originalStyle = chip.getAttribute('style');
        const canvas = document.createElement('canvas');
        canvas.width = 1;
        canvas.height = 1;
        const context = canvas.getContext('2d', { willReadFrequently: true });
        const parseColor = value => {
            context.clearRect(0, 0, 1, 1);
            context.fillStyle = value;
            context.fillRect(0, 0, 1, 1);
            const [r, g, b, alpha] = context.getImageData(0, 0, 1, 1).data;
            return { r, g, b, a: alpha / 255 };
        };
        const over = (foreground, background) => {
            const alpha = foreground.a + background.a * (1 - foreground.a);
            if (alpha === 0) return { r: 0, g: 0, b: 0, a: 0 };
            return {
                r: (foreground.r * foreground.a + background.r * background.a * (1 - foreground.a)) / alpha,
                g: (foreground.g * foreground.a + background.g * background.a * (1 - foreground.a)) / alpha,
                b: (foreground.b * foreground.a + background.b * background.a * (1 - foreground.a)) / alpha,
                a: alpha,
            };
        };
        const effectiveBackground = element => {
            let background = { r: 0, g: 0, b: 0, a: 0 };
            for (let node = element; node; node = node.parentElement) {
                background = over(background, parseColor(getComputedStyle(node).backgroundColor));
                if (background.a >= 0.999) return background;
            }
            return over(background, { r: 255, g: 255, b: 255, a: 1 });
        };
        const luminance = color => {
            const channel = value => {
                const normalized = value / 255;
                return normalized <= 0.04045
                    ? normalized / 12.92
                    : Math.pow((normalized + 0.055) / 1.055, 2.4);
            };
            return 0.2126 * channel(color.r) + 0.7152 * channel(color.g) + 0.0722 * channel(color.b);
        };
        const measure = () => {
            const style = getComputedStyle(chip);
            const background = effectiveBackground(chip);
            const foreground = over(parseColor(style.color), background);
            const foregroundLuminance = luminance(foreground);
            const backgroundLuminance = luminance(background);
            return {
                foreground: style.color,
                background: `rgb(${Math.round(background.r)}, ${Math.round(background.g)}, ${Math.round(background.b)})`,
                ratio: (Math.max(foregroundLuminance, backgroundLuminance) + 0.05)
                    / (Math.min(foregroundLuminance, backgroundLuminance) + 0.05),
                fontSize: style.fontSize,
                fontWeight: style.fontWeight,
            };
        };
        const settle = () => new Promise(resolve =>
            requestAnimationFrame(() => requestAnimationFrame(resolve))
        );
        const results = [];
        for (const theme of ['light', 'dark']) {
            root.setAttribute('data-theme', theme);
            await settle();
            const baseline = measure();
            chip.style.setProperty('color', baseline.background, 'important');
            await settle();
            const injected = measure();
            if (originalStyle === null) chip.removeAttribute('style');
            else chip.setAttribute('style', originalStyle);
            await settle();
            const restored = measure();
            results.push({ theme, ...baseline, injectedRatio: injected.ratio,
                restoredRatio: restored.ratio });
        }
        if (originalTheme === null) root.removeAttribute('data-theme');
        else root.setAttribute('data-theme', originalTheme);
        await settle();
        return results;
    })()"#).await;
    let chip_contrast = chip_contrast
        .as_array()
        .expect("light/dark KPI status-chip contrast results");
    assert_eq!(chip_contrast.len(), 2, "{chip_contrast:?}");
    for state in chip_contrast {
        let ratio = state["ratio"].as_f64().expect("computed contrast ratio");
        let injected = state["injectedRatio"]
            .as_f64()
            .expect("injected contrast ratio");
        let restored = state["restoredRatio"]
            .as_f64()
            .expect("restored contrast ratio");
        assert!(
            injected < 4.5,
            "the contrast negative control was not detected: {state}"
        );
        assert!(
            (restored - ratio).abs() <= 0.01,
            "the contrast negative control did not restore cleanly: {state}"
        );
        assert!(
            ratio >= 4.5,
            "KPI status-chip text must clear WCAG AA in both themes: {state}"
        );
    }
    harness
        .set_viewport(ViewportSize::new(1280, 800))
        .await
        .unwrap();
    let label_selector = "[data-selectable-summary-card='review'] [title]";
    let before = eval_json(&harness, &format!(r#"(() => {{
        const label = document.querySelector({label_selector:?});
        return {{clamp: getComputedStyle(label).webkitLineClamp, height: label.clientHeight, title: label.title, text: label.textContent}};
    }})()"#)).await;
    assert_eq!(before["clamp"], json!("2"));
    assert_eq!(before["title"], before["text"]);
    click(&harness, "[data-testid='summary-wrap']").await;
    let after = eval_json(&harness, &format!(r#"(() => {{
        const label = document.querySelector({label_selector:?});
        return {{clamp: getComputedStyle(label).webkitLineClamp, height: label.clientHeight, scrollHeight: label.scrollHeight}};
    }})()"#)).await;
    assert_eq!(after["clamp"], json!("none"));
    assert!(
        after["height"].as_u64().unwrap() > before["height"].as_u64().unwrap(),
        "unclamped label did not grow: {before} -> {after}"
    );
    assert_eq!(
        after["height"], after["scrollHeight"],
        "wrapped label remains clipped"
    );
    eval_json(&harness, "(() => { const card = document.querySelector('[data-selectable-summary-card=review]'); card.scrollIntoView({block:'center'}); card.focus(); return true; })()").await;
    harness.press_key_sequence(&[Key::Space]).await.unwrap();
    tokio::time::sleep(Duration::from_millis(250)).await;
    assert_eq!(eval_json(&harness, "document.querySelector('[data-selectable-summary-card=review]').getAttribute('aria-checked')").await, json!("true"));
    click(&harness, "[data-testid='chip-remove']").await;
    assert_eq!(
        eval_json(
            &harness,
            "document.querySelectorAll('[data-kpi-status-chip]').length"
        )
        .await,
        json!(0)
    );
    assert_no_browser_errors(&harness, "Office status chip and wrapped summary").await;
}

/// A revision can precede nested option mounting. Reconciliation must follow
/// the DOM mutation without manufacturing a user change, and stop on unmount.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn delayed_select_options_reconcile_after_revision_and_dispose_cleanly() {
    let harness = harness_at("/components/office-select-regressions").await;
    wait_for_selector(&harness, "#office-select-fixture").await;
    begin_browser_error_capture(&harness).await;
    eval_json(
        &harness,
        r#"(() => {
        const active = new Set();
        const prototype = MutationObserver.prototype;
        const observe = prototype.observe;
        const disconnect = prototype.disconnect;
        prototype.observe = function(target, options) {
            const result = observe.call(this, target, options);
            if (target.id === 'delayed-office-select') active.add(this);
            return result;
        };
        prototype.disconnect = function() {
            active.delete(this);
            return disconnect.call(this);
        };
        window.__selectObservers = { active, restore() {
            prototype.observe = observe;
            prototype.disconnect = disconnect;
        }};
        return true;
    })()"#,
    )
    .await;
    click(&harness, "[data-testid='select-mount']").await;
    click(&harness, "[data-testid='select-revision']").await;
    assert_eq!(
        eval_json(
            &harness,
            "document.getElementById('delayed-office-select').options.length"
        )
        .await,
        json!(0)
    );
    click(&harness, "[data-testid='select-options']").await;
    wait_for_selector(&harness, "#delayed-office-select option[value='virtual']").await;
    let accepted = eval_json(
        &harness,
        r#"(() => ({
        value: document.getElementById('delayed-office-select').value,
        model: document.querySelector('[data-testid="select-accepted"]').textContent,
        changes: document.querySelector('[data-testid="select-changes"]').textContent,
        observers: window.__selectObservers.active.size,
    }))()"#,
    )
    .await;
    assert_eq!(
        accepted["value"],
        json!("virtual"),
        "late options replaced accepted selection: {accepted}"
    );
    assert_eq!(accepted["model"], json!("virtual"));
    assert_eq!(
        accepted["changes"],
        json!("0"),
        "DOM reconciliation is not a user change"
    );
    assert_eq!(accepted["observers"], json!(1));

    for _ in 0..3 {
        eval_json(
            &harness,
            r#"(() => {
            const select = document.getElementById('delayed-office-select');
            select.querySelector('optgroup').append(new Option('Late', 'late'));
            document.querySelector('[data-testid="select-unmount"]').click();
            return true;
        })()"#,
        )
        .await;
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(
            eval_json(&harness, "window.__selectObservers.active.size").await,
            json!(0),
            "unmounted select retained a DOM observer"
        );
        click(&harness, "[data-testid='select-mount']").await;
        assert_eq!(
            eval_json(&harness, "window.__selectObservers.active.size").await,
            json!(1),
            "remount must own exactly one observer"
        );
        assert_eq!(
            eval_json(
                &harness,
                "document.getElementById('delayed-office-select').value"
            )
            .await,
            json!("virtual")
        );
    }
    click(&harness, "[data-testid='select-unmount']").await;
    assert_eq!(
        eval_json(&harness, "window.__selectObservers.active.size").await,
        json!(0)
    );
    eval_json(&harness, "(() => { window.__selectObservers.restore(); delete window.__selectObservers; return true; })()").await;
    assert_no_browser_errors(&harness, "Select delayed options and observer cleanup").await;
}

/// Stable keys retain option nodes while labels/eligibility remain reactive;
/// a controlled refresh must not emit a user change or display another dataset.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn dataset_refresh_preserves_nodes_and_updates_same_key_metadata() {
    let harness = harness_at("/components/office-select-regressions").await;
    wait_for_selector(&harness, "#stable-office-select option[value='virtual']").await;
    begin_browser_error_capture(&harness).await;
    eval_json(&harness, r#"(() => {
        window.__datasetVirtualOption = document.querySelector('#stable-office-select option[value="virtual"]');
        window.__datasetRealOption = document.querySelector('#stable-office-select option[value="real"]');
        return true;
    })()"#).await;
    click(&harness, "[data-testid='dataset-refresh']").await;
    let refreshed_identity = eval_json(
        &harness,
        r#"(() => ({
            virtualSame: window.__datasetVirtualOption === document.querySelector('#stable-office-select option[value="virtual"]'),
            realSame: window.__datasetRealOption === document.querySelector('#stable-office-select option[value="real"]'),
        }))()"#,
    )
    .await;
    assert_eq!(
        refreshed_identity["virtualSame"],
        json!(true),
        "identical dataset refresh replaced the virtual option"
    );
    assert_eq!(
        refreshed_identity["realSame"],
        json!(true),
        "identical dataset refresh replaced the real option"
    );
    click(&harness, "[data-testid='dataset-relabel']").await;
    click(&harness, "[data-testid='dataset-reorder']").await;
    let state = eval_json(
        &harness,
        r#"(() => {
        const select = document.getElementById('stable-office-select');
        const option = select.querySelector('option[value="virtual"]');
        return {
            virtualSame: window.__datasetVirtualOption === option,
            realSame: window.__datasetRealOption === select.querySelector('option[value="real"]'),
            label: option.textContent,
            disabled: option.disabled,
            value: select.value,
            model: document.querySelector('[data-testid="select-accepted"]').textContent,
            changes: document.querySelector('[data-testid="select-changes"]').textContent,
            status: document.querySelector('[data-dataset-selector-status]').textContent,
        };
    })()"#,
    )
    .await;
    assert_eq!(state["virtualSame"], json!(true));
    assert_eq!(state["realSame"], json!(true));
    assert_eq!(state["label"], json!("Oficina virtual actualizada"));
    assert_eq!(state["disabled"], json!(true));
    assert_eq!(state["value"], json!("virtual"));
    assert_eq!(state["model"], json!("virtual"));
    assert_eq!(state["changes"], json!("0"));
    assert!(
        state["status"]
            .as_str()
            .unwrap()
            .contains("Oficina virtual actualizada")
    );
    // Negative control: replacing a same-key node must trip the identity
    // oracle even when every visible attribute and the value are identical.
    let identity_control = eval_json(&harness, r#"(() => {
        const original = window.__datasetVirtualOption;
        const replacement = original.cloneNode(true);
        original.replaceWith(replacement);
        const caught = window.__datasetVirtualOption !== document.querySelector('#stable-office-select option[value="virtual"]');
        replacement.replaceWith(original);
        return {caught, restored: window.__datasetVirtualOption === document.querySelector('#stable-office-select option[value="virtual"]')};
    })()"#).await;
    assert_eq!(identity_control, json!({"caught": true, "restored": true}));

    // Reordered options are disabled Virtual, Other, Real. Home skips the
    // disabled Virtual option to Other; ArrowDown reaches Real, and only the
    // confirmed keyboard gesture may commit.
    eval_json(&harness, "(() => { const select = document.getElementById('stable-office-select'); select.scrollIntoView({block:'center'}); select.focus(); return true; })()").await;
    harness.press_key_sequence(&[Key::Space]).await.unwrap();
    harness
        .press_key_sequence(&[Key::Home, Key::ArrowDown, Key::Enter])
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(250)).await;
    assert_eq!(
        eval_json(
            &harness,
            "document.getElementById('stable-office-select').value"
        )
        .await,
        json!("real")
    );
    assert_eq!(
        eval_json(
            &harness,
            "document.querySelector('[data-testid=select-accepted]').textContent"
        )
        .await,
        json!("real")
    );
    assert_eq!(
        eval_json(
            &harness,
            "document.querySelector('[data-testid=select-changes]').textContent"
        )
        .await,
        json!("1")
    );
    eval_json(
        &harness,
        "(() => { delete window.__datasetVirtualOption; delete window.__datasetRealOption; return true; })()",
    )
    .await;
    assert_no_browser_errors(&harness, "DatasetSelector option identity and metadata").await;
}

/// Attributes spread onto `Tooltip` belong to its one semantic root, and a
/// bubbled child activation must reach the spread handler exactly once.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn tooltip_spread_attributes_and_click_share_one_root() {
    let harness = harness_at("/components/office-select-regressions").await;
    wait_for_selector(&harness, "[data-testid='tooltip-spread-trigger']").await;
    begin_browser_error_capture(&harness).await;

    let state = eval_json(
        &harness,
        r#"(() => {
            const trigger = document.querySelector('[data-testid="tooltip-spread-trigger"]');
            const root = trigger.closest('.tooltip');
            return {
                tooltipRoots: document.querySelectorAll('.tooltip[data-tooltip-probe="landed"]').length,
                sameRoot: root === document.querySelector('.tooltip[data-tooltip-probe="landed"]'),
                probe: root?.getAttribute('data-tooltip-probe'),
                classLanded: root?.classList.contains('office-tooltip-spread'),
                styleLanded: root?.style.getPropertyValue('--office-tooltip-spread').trim(),
                tip: root?.getAttribute('data-tip'),
                clicks: document.querySelector('[data-testid="tooltip-spread-clicks"]').textContent,
            };
        })()"#,
    )
    .await;
    assert_eq!(state["tooltipRoots"], json!(1), "{state}");
    assert_eq!(state["sameRoot"], json!(true), "{state}");
    assert_eq!(state["probe"], json!("landed"), "{state}");
    assert_eq!(state["classLanded"], json!(true), "{state}");
    assert_eq!(state["styleLanded"], json!("1"), "{state}");
    assert_eq!(state["tip"], json!("hint"), "{state}");
    assert_eq!(state["clicks"], json!("0"), "{state}");

    click(&harness, "[data-testid='tooltip-spread-trigger']").await;
    assert_eq!(
        eval_json(
            &harness,
            "document.querySelector('[data-testid=tooltip-spread-clicks]').textContent",
        )
        .await,
        json!("1"),
        "one child activation must produce exactly one spread click receipt"
    );
    assert_no_browser_errors(&harness, "Tooltip spread attributes and click").await;
}

/// Declaration defaults seed only an untouched preference model. A controlled
/// consumer can accept later keyboard changes, Reset restores the declaration,
/// and an explicit all-visible model remains authoritative.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn hidden_by_default_columns_seed_controlled_ui_and_reset_to_declarations() {
    let harness = harness_at("/components/office-entity-defaults").await;
    wait_for_selector(
        &harness,
        "[data-testid='seeded-defaults-table'] tbody tr[data-entity-row-key]",
    )
    .await;
    begin_browser_error_capture(&harness).await;

    let inspect = || {
        let harness = &harness;
        async move {
            eval_json(
                harness,
                r#"(() => {
                    const seeded = document.querySelector('[data-testid="seeded-defaults-table"]');
                    const explicit = document.querySelector('[data-testid="explicit-visible-table"]');
                    const headers = root => Array.from(
                        root.querySelectorAll('thead tr:first-child th[data-entity-column]')
                    ).map(cell => cell.dataset.entityColumn);
                    const filterControls = Array.from(
                        seeded.querySelectorAll('[data-entity-filter-control="rank"]')
                    );
                    return {
                        seededHeaders: headers(seeded),
                        seededOfficeCells: seeded.querySelectorAll('tbody td[data-entity-column="office"]').length,
                        seededResetDisabled: seeded.querySelector('[data-entity-reset-columns]').disabled,
                        seededPreferences: JSON.parse(
                            document.querySelector('[data-testid="seeded-defaults-preferences"]').textContent
                        ),
                        seededChanges: document.querySelector('[data-testid="seeded-defaults-change-count"]').textContent,
                        explicitHeaders: headers(explicit),
                        explicitOfficeCells: explicit.querySelectorAll('tbody td[data-entity-column="office"]').length,
                        explicitPreferences: JSON.parse(
                            document.querySelector('[data-testid="explicit-visible-preferences"]').textContent
                        ),
                        filterControls: filterControls.length,
                        filterDescriptions: filterControls.map(control => ({
                            title: control.getAttribute('title'),
                            aria: control.getAttribute('aria-description'),
                        })),
                    };
                })()"#,
            )
            .await
        }
    };

    let initial = inspect().await;
    assert_eq!(initial["seededHeaders"], json!(["client", "rank"]));
    assert_eq!(initial["seededOfficeCells"], json!(0));
    assert_eq!(initial["seededResetDisabled"], json!(true));
    assert_eq!(initial["seededChanges"], json!("0"));
    assert_eq!(
        initial["explicitHeaders"],
        json!(["client", "office", "rank"])
    );
    assert_eq!(initial["explicitOfficeCells"], json!(2));
    assert_eq!(initial["explicitPreferences"]["hidden_columns"], json!([]));
    assert!(
        initial["filterControls"].as_u64().unwrap_or(0) >= 1,
        "typed rank filter did not render: {initial}"
    );
    assert!(
        initial["filterDescriptions"]
            .as_array()
            .unwrap()
            .iter()
            .all(|description| description
                == &json!({
                    "title": "Matches any part of the rank label",
                    "aria": "Matches any part of the rank label",
                })),
        "typed filter description must reach every rendered placement: {initial}"
    );

    harness
        .page()
        .find_element("[data-testid='seeded-defaults-table'] [data-entity-column-chooser]")
        .await
        .expect("find seeded column chooser")
        .focus()
        .await
        .expect("focus seeded column chooser");
    harness
        .press_key_sequence(&[Key::Enter])
        .await
        .expect("open seeded column chooser with Enter");
    // Move into the menu with the real Tab journey. A direct CDP
    // `Element.focus()` does not reliably populate `focusout.relatedTarget`,
    // which correctly makes the dropdown treat that synthetic jump as focus
    // leaving the widget and close itself.
    harness
        .press_key_sequence(&[Key::Tab, Key::Home])
        .await
        .expect("move into the seeded chooser and highlight its first item");
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const root = document.querySelector('[data-testid="seeded-defaults-table"]');
                const menu = root.querySelector('[role="menu"]');
                const active = document.getElementById(menu.getAttribute('aria-activedescendant'));
                return {
                    focused: document.activeElement === menu,
                    expanded: root.querySelector('[data-entity-column-chooser]').getAttribute('aria-expanded'),
                    activeColumn: active?.closest('[data-entity-column]')?.dataset.entityColumn ?? null,
                };
            })()"#,
        )
        .await,
        json!({ "focused": true, "expanded": "true", "activeColumn": "office" }),
        "the real keyboard journey must remain inside the open Office chooser"
    );
    harness
        .press_key_sequence(&[Key::Space])
        .await
        .expect("show the hidden-by-default Office column with Space");
    tokio::time::sleep(Duration::from_millis(150)).await;

    let shown = inspect().await;
    assert_eq!(shown["seededHeaders"], json!(["client", "office", "rank"]));
    assert_eq!(shown["seededOfficeCells"], json!(2));
    assert_eq!(shown["seededResetDisabled"], json!(false));
    assert_eq!(shown["seededPreferences"]["hidden_columns"], json!([]));
    assert_eq!(
        shown["seededPreferences"]["column_order"],
        json!(["client", "office", "rank"])
    );
    assert_eq!(shown["seededChanges"], json!("1"));

    harness
        .press_key_sequence(&[Key::Escape])
        .await
        .expect("close seeded column chooser");
    harness
        .page()
        .find_element("[data-testid='seeded-defaults-table'] [data-entity-reset-columns]")
        .await
        .expect("find seeded Reset columns button")
        .focus()
        .await
        .expect("focus seeded Reset columns button");
    harness
        .press_key_sequence(&[Key::Space])
        .await
        .expect("reset seeded columns with Space");
    tokio::time::sleep(Duration::from_millis(150)).await;

    let reset = inspect().await;
    assert_eq!(reset["seededHeaders"], json!(["client", "rank"]));
    assert_eq!(reset["seededOfficeCells"], json!(0));
    assert_eq!(reset["seededResetDisabled"], json!(true));
    assert_eq!(
        reset["seededPreferences"]["hidden_columns"],
        json!(["office"])
    );
    assert_eq!(
        reset["seededPreferences"]["column_order"],
        json!(["client", "office", "rank"])
    );
    assert_eq!(reset["seededChanges"], json!("2"));
    assert_eq!(
        reset["explicitHeaders"],
        json!(["client", "office", "rank"])
    );
    assert_eq!(reset["explicitOfficeCells"], json!(2));
    assert_eq!(reset["explicitPreferences"]["hidden_columns"], json!([]));

    assert_no_browser_errors(
        &harness,
        "EntityTable declaration defaults and explicit all-visible intent",
    )
    .await;
}

async fn assert_entity_projection_matches_wide_dom(
    harness: &pixelproof_web::Harness,
    context: &str,
) {
    let state = oracle(harness).await;
    let projection = &state["state"]["entity_table.display_projection"];
    let projected_columns = projection["columns"]
        .as_array()
        .unwrap_or_else(|| panic!("missing projected columns for {context}: {projection}"));
    let column_ids = projected_columns
        .iter()
        .map(|column| column["id"].clone())
        .collect::<Vec<_>>();
    let encoded_ids = serde_json::to_string(&column_ids).expect("encode projected column IDs");
    let dom = eval_json(
        harness,
        &format!(
            r#"(() => {{
                const ids = {encoded_ids};
                const table = document.querySelector('[data-entity-table-grid]');
                const columns = ids.map(id => {{
                    const th = table.querySelector(`thead tr:first-child th[data-entity-column="${{id}}"]`);
                    const sort = th.querySelector('[data-entity-sort-column]');
                    const label = sort
                        ? sort.querySelector(':scope > span > span:first-child').textContent.trim()
                        : th.querySelector(':scope > span').textContent.trim();
                    return {{ id, label, is_action: false }};
                }});
                const rows = Array.from(table.querySelectorAll('tbody tr[data-entity-row-key]')).map(row => ({{
                    key: row.dataset.entityRowKey,
                    cells: ids.map(id => row.querySelector(`td[data-entity-column="${{id}}"]`).textContent.trim()),
                }}));
                return {{ columns, rows }};
            }})()"#,
        ),
    )
    .await;
    assert_eq!(
        dom["columns"], projection["columns"],
        "projected columns diverged from the wide DOM after {context}"
    );
    let all_rows = projection["all_filtered_rows"]
        .as_array()
        .unwrap_or_else(|| panic!("missing projected rows for {context}: {projection}"));
    let start = projection["current_page_start"]
        .as_u64()
        .expect("projected current-page start") as usize;
    let end = projection["current_page_end"]
        .as_u64()
        .expect("projected current-page end") as usize;
    assert_eq!(
        dom["rows"],
        Value::Array(all_rows[start..end].to_vec()),
        "projected current-page rows diverged from the wide DOM after {context}"
    );
}

async fn mark_entity_table_geometry(harness: &pixelproof_web::Harness) -> Value {
    eval_json(
        harness,
        r#"(() => {
            const root = document.querySelector('[data-entity-table]');
            const table = root.querySelector('[data-entity-table-grid]');
            const viewport = table.parentElement.parentElement;
            const headers = Array.from(table.querySelectorAll('thead tr:first-child th'));
            const cells = Array.from(table.querySelectorAll('tbody tr:first-child td'))
                .filter(cell => getComputedStyle(cell).display !== 'none');
            const box = element => {
                const rect = element.getBoundingClientRect();
                return [rect.x, rect.y, rect.width, rect.height, rect.right, rect.bottom];
            };
            table.dataset.geometryNodeId = `entity-table-${Math.random()}`;
            headers.forEach((cell, index) => {
                cell.dataset.geometryNodeId = `entity-header-${index}-${Math.random()}`;
            });
            if (viewport.scrollWidth > viewport.clientWidth) {
                viewport.scrollLeft = Math.min(73, viewport.scrollWidth - viewport.clientWidth);
            }
            root.__lduiEntityGeometryBaseline = {
                table: box(table),
                viewport: box(viewport),
                headers: headers.map(box),
                cells: cells.map(box),
                tableNode: table.dataset.geometryNodeId,
                headerNodes: headers.map(cell => cell.dataset.geometryNodeId),
                scrollLeft: viewport.scrollLeft,
            };
            return {
                headers: headers.length,
                cells: cells.length,
                scrollLeft: viewport.scrollLeft,
                scrollWidth: viewport.scrollWidth,
                clientWidth: viewport.clientWidth,
            };
        })()"#,
    )
    .await
}

async fn compare_entity_table_geometry(harness: &pixelproof_web::Harness) -> Value {
    eval_json(
        harness,
        r#"(() => {
            const root = document.querySelector('[data-entity-table]');
            const before = root.__lduiEntityGeometryBaseline;
            const table = root.querySelector('[data-entity-table-grid]');
            const viewport = table.parentElement.parentElement;
            const headers = Array.from(table.querySelectorAll('thead tr:first-child th'));
            const cells = Array.from(table.querySelectorAll('tbody tr:first-child td'))
                .filter(cell => getComputedStyle(cell).display !== 'none');
            const box = element => {
                const rect = element.getBoundingClientRect();
                return [rect.x, rect.y, rect.width, rect.height, rect.right, rect.bottom];
            };
            const after = {
                table: box(table),
                viewport: box(viewport),
                headers: headers.map(box),
                cells: cells.map(box),
                tableNode: table.dataset.geometryNodeId ?? null,
                headerNodes: headers.map(cell => cell.dataset.geometryNodeId ?? null),
                scrollLeft: viewport.scrollLeft,
            };
            const deltas = [];
            const visit = (left, right) => {
                if (Array.isArray(left)) {
                    left.forEach((value, index) => visit(value, right[index]));
                } else {
                    deltas.push(Math.abs(left - right));
                }
            };
            visit(before.table, after.table);
            visit(before.viewport, after.viewport);
            visit(before.headers, after.headers);
            visit(before.cells, after.cells);
            return {
                maxDelta: Math.max(0, ...deltas),
                sameTableNode: before.tableNode === after.tableNode,
                sameHeaderNodes: JSON.stringify(before.headerNodes) === JSON.stringify(after.headerNodes),
                beforeScrollLeft: before.scrollLeft,
                afterScrollLeft: after.scrollLeft,
                before,
                after,
            };
        })()"#,
    )
    .await
}

fn assert_entity_table_geometry_unchanged(result: &Value, journey: &str) {
    assert_eq!(
        result["sameTableNode"],
        json!(true),
        "{journey} replaced the table node: {result}"
    );
    assert_eq!(
        result["sameHeaderNodes"],
        json!(true),
        "{journey} replaced header nodes: {result}"
    );
    assert_eq!(
        result["beforeScrollLeft"], result["afterScrollLeft"],
        "{journey} changed the horizontal scroll origin: {result}"
    );
    assert!(
        result["maxDelta"]
            .as_f64()
            .is_some_and(|delta| delta <= 0.5),
        "{journey} moved table shell geometry by more than 0.5px: {result}"
    );
}

async fn viewport_fit_snapshot(harness: &pixelproof_web::Harness) -> Value {
    eval_json(
        harness,
        r#"(() => {
            const root = document.querySelector('#entity-viewport-fit-fixture [data-entity-table]');
            const region = root.querySelector('[data-entity-focus-region]');
            const rows = Array.from(root.querySelectorAll('[data-entity-table-grid] tbody tr'));
            const effective = Number(root.dataset.entityEffectivePageSize);
            const configured = Number(root.dataset.entityConfiguredPageSize);
            const pageButtons = Array.from(root.querySelectorAll('[data-entity-page]'))
                .filter(button => /^\d+$/.test(button.dataset.entityPage));
            const currentPage = Number(pageButtons.find(button => button.disabled)?.dataset.entityPage ?? 1);
            const verticalScrollers = Array.from(root.querySelectorAll('*')).filter(element => {
                const overflow = getComputedStyle(element).overflowY;
                return (overflow === 'auto' || overflow === 'scroll')
                    && element.scrollHeight > element.clientHeight + 1;
            });
            const last = rows.at(-1)?.getBoundingClientRect();
            const regionRect = region.getBoundingClientRect();
            const viewportWidth = document.documentElement.clientWidth;
            const overflowing = Array.from(document.querySelectorAll('body *'))
                .map(element => ({ element, rect: element.getBoundingClientRect() }))
                .filter(({ rect }) => rect.right > viewportWidth + 1 || rect.left < -1)
                .slice(0, 8)
                .map(({ element, rect }) => ({
                    tag: element.tagName,
                    id: element.id,
                    className: String(element.className),
                    left: rect.left,
                    right: rect.right,
                    width: rect.width,
                }));
            return {
                effective,
                configured,
                rows: rows.length,
                first: rows[0]?.dataset.rowKey ?? null,
                currentPage,
                totalPages: Math.max(1, Math.ceil(60 / effective)),
                rootHeight: root.getBoundingClientRect().height,
                regionHeight: region.clientHeight,
                regionScrollHeight: region.scrollHeight,
                regionScrolls: region.scrollHeight > region.clientHeight + 1,
                verticalScrollers: verticalScrollers.length,
                clippedLastRow: !!last && last.bottom > regionRect.bottom + 1,
                pageOverflow: document.documentElement.scrollWidth > document.documentElement.clientWidth + 1,
                documentWidth: document.documentElement.scrollWidth,
                viewportWidth,
                overflowing,
                rowsPerPageLabel: root.querySelector('label span')?.textContent.trim() ?? null,
                rowHeights: rows.map(row => row.getBoundingClientRect().height),
                rowTops: rows.map(row => row.getBoundingClientRect().top - regionRect.top),
                tableHeight: root.querySelector('[data-entity-table-grid]').getBoundingClientRect().height,
                headerHeight: root.querySelector('thead')?.getBoundingClientRect().height ?? null,
                regionOffsetHeight: region.offsetHeight,
                horizontalScrollbar: region.offsetHeight - region.clientHeight,
            };
        })()"#,
    )
    .await
}

/// Reads the four surfaces ldui-5p06 requires to agree -- the rendered body,
/// the `Showing x-y of z` summary, the rows-per-page control, and the pager --
/// plus the consumer-visible `on_page_size_resolved` readout, in ONE
/// evaluation so they are sampled from a single rendered frame.
async fn page_size_agreement_snapshot(harness: &pixelproof_web::Harness) -> Value {
    eval_json(
        harness,
        r#"(() => {
            const root = document.querySelector('#entity-viewport-fit-fixture [data-entity-table]');
            const select = root.querySelector('#viewport-fit-page-size');
            const selectedOption = select.options[select.selectedIndex];
            const rows = root.querySelectorAll('[data-entity-table-grid] tbody tr').length;
            const summary = root.querySelector('[data-entity-table-footer] span.text-sm')
                ?.textContent.trim() ?? null;
            const match = /Showing (\d+)-(\d+) of (\d+)/.exec(summary ?? '');
            const pageButtons = Array.from(root.querySelectorAll('[data-entity-page]'))
                .filter(button => /^\d+$/.test(button.dataset.entityPage));
            return {
                mode: root.dataset.entityPageSizeMode,
                effective: Number(root.dataset.entityEffectivePageSize),
                configured: Number(root.dataset.entityConfiguredPageSize),
                rows,
                controlValue: select.value,
                controlLabel: selectedOption ? selectedOption.textContent.trim() : null,
                optionValues: Array.from(select.options).map(option => option.value),
                summary,
                summaryStart: match ? Number(match[1]) : null,
                summaryEnd: match ? Number(match[2]) : null,
                summaryTotal: match ? Number(match[3]) : null,
                advertisedPages: pageButtons.length,
                lastAdvertisedPage: pageButtons.length
                    ? Number(pageButtons.at(-1).dataset.entityPage)
                    : null,
                nextDisabled: root.querySelector('[data-entity-page="next"]').disabled,
                resolved: document.querySelector('[data-testid="viewport-fit-resolved"]')
                    ?.textContent.trim() ?? null,
            };
        })()"#,
    )
    .await
}

fn assert_one_page_size_everywhere(snapshot: &Value, context: &str) {
    let effective = snapshot["effective"]
        .as_u64()
        .unwrap_or_else(|| panic!("{context}: no effective page size: {snapshot}"));
    let total = snapshot["summaryTotal"]
        .as_u64()
        .unwrap_or_else(|| panic!("{context}: no summary total: {snapshot}"));
    let start = snapshot["summaryStart"].as_u64().expect("summary start");
    let end = snapshot["summaryEnd"].as_u64().expect("summary end");

    assert_eq!(
        snapshot["rows"].as_u64(),
        Some(effective.min(total)),
        "{context}: the body renders a different count than the resolved page size: {snapshot}"
    );
    assert_eq!(
        end - start + 1,
        snapshot["rows"].as_u64().expect("rendered rows"),
        "{context}: the summary range disagrees with the rendered body: {snapshot}"
    );
    assert_eq!(
        snapshot["lastAdvertisedPage"].as_u64(),
        Some(total.div_ceil(effective).min(3)),
        "{context}: the first-page window must contain up to three valid page numbers: {snapshot}"
    );
    assert_eq!(
        snapshot["nextDisabled"],
        json!(total <= effective),
        "{context}: {snapshot}"
    );
    // The control names the MODE, and its label carries the resolved count --
    // it can never read a number the body is not rendering.
    let control_value = snapshot["controlValue"].as_str().expect("control value");
    let control_label = snapshot["controlLabel"].as_str().expect("control label");
    if snapshot["mode"] == json!("auto") {
        assert_eq!(control_value, "auto", "{context}: {snapshot}");
        assert!(
            control_label.contains(&effective.to_string()),
            "{context}: the auto option must name the rows it fitted: {snapshot}"
        );
        assert_eq!(
            snapshot["resolved"].as_str(),
            Some(format!("auto:{effective}").as_str()),
            "{context}: on_page_size_resolved disagrees with the DOM: {snapshot}"
        );
    } else {
        assert_eq!(
            control_value,
            effective.to_string(),
            "{context}: {snapshot}"
        );
        assert_eq!(
            control_label,
            effective.to_string(),
            "{context}: {snapshot}"
        );
        assert_eq!(
            snapshot["resolved"].as_str(),
            Some(format!("fixed:{effective}").as_str()),
            "{context}: on_page_size_resolved disagrees with the DOM: {snapshot}"
        );
    }
}

async fn choose_page_size(harness: &pixelproof_web::Harness, value: &str) {
    let expression = format!(
        r#"(() => {{
            const select = document.querySelector('#viewport-fit-page-size');
            select.value = {value:?};
            select.dispatchEvent(new Event('change', {{ bubbles: true }}));
            return select.value;
        }})()"#
    );
    assert_eq!(
        eval_json(harness, &expression).await,
        json!(value),
        "the rows-per-page control did not accept `{value}`"
    );
    tokio::time::sleep(Duration::from_millis(250)).await;
}

async fn choose_page_size_with_keyboard(harness: &pixelproof_web::Harness, value: &str) {
    let option_index = eval_json(
        harness,
        &format!(
            r#"(() => {{
                const select = document.querySelector('#viewport-fit-page-size');
                select.scrollIntoView({{ block: 'center' }});
                select.focus();
                return [...select.options].findIndex(option => option.value === {value:?});
            }})()"#,
        ),
    )
    .await
    .as_i64()
    .expect("page-size option index");
    assert!(option_index >= 0, "missing page-size option {value}");

    harness
        .press_key_sequence(&[Key::Space])
        .await
        .expect("open native page-size select");
    let mut keys = vec![Key::Home];
    keys.extend((0..option_index).map(|_| Key::ArrowDown));
    keys.push(Key::Enter);
    harness
        .press_key_sequence(&keys)
        .await
        .expect("commit native page-size selection");
    tokio::time::sleep(Duration::from_millis(250)).await;
}

async fn page_size_label_clearance(harness: &pixelproof_web::Harness, labels: &[&str]) -> Value {
    let labels = serde_json::to_string(labels).expect("encode page-size labels");
    eval_json(
        harness,
        &format!(
            r#"(() => {{
                const select = document.querySelector('#viewport-fit-page-size');
                const style = getComputedStyle(select);
                const canvas = document.createElement('canvas');
                const context = canvas.getContext('2d');
                context.font = style.font;
                const contentWidth = select.clientWidth
                    - Number.parseFloat(style.paddingInlineStart)
                    - Number.parseFloat(style.paddingInlineEnd);
                return {{
                    controlWidth: select.getBoundingClientRect().width,
                    paddingInlineStart: Number.parseFloat(style.paddingInlineStart),
                    paddingInlineEnd: Number.parseFloat(style.paddingInlineEnd),
                    contentWidth,
                    labels: {labels}.map(label => {{
                        const textWidth = context.measureText(label).width;
                        return {{ label, textWidth, clearance: contentWidth - textWidth }};
                    }}),
                }};
            }})()"#,
        ),
    )
    .await
}

/// ldui-tfx7: a select's label never paints under its native arrow, at any
/// SelectSize, however narrow the column (pixel comparison, see body).
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn select_labels_never_paint_under_the_native_arrow_at_any_size() {
    // ldui-tfx7 (4iiz-etl bd_4iiz-etl-2m7u): in a narrow column the auto-
    // filter select's label ran across the trailing padding and under the
    // arrow. The arrow is background paint and daisyUI 5.5's base-select
    // label is internal, so no DOM sweep can see the collision -- compare
    // PIXELS. For every SelectSize, two selects built from the REAL rendered
    // filter control's class list (so this exercises the component and the
    // served stylesheet, not a copy of either) sit side by side: one with a
    // label far wider than the column, one with an empty label. Their
    // trailing-padding strips, which hold the arrow and nothing else, must be
    // pixel-identical. Negative control: restore daisyUI's own
    // `overflow: hidden` on the long one and the strips must DIFFER, or the
    // detector cannot see text at all.
    let harness = harness_at("/components/client-snapshot-list").await;
    wait_for_selector(&harness, "select[data-entity-filter-kind=\"select\"]").await;
    begin_browser_error_capture(&harness).await;

    const SIZES: [&str; 5] = [
        "select-xs",
        "select-sm",
        "select-md",
        "select-lg",
        "select-xl",
    ];
    let setup = eval_json(
        &harness,
        r#"(() => {
            const real = document.querySelector('select[data-entity-filter-kind="select"]');
            const base = [...real.classList].filter(c => !/^select-(xs|sm|md|lg|xl)$/.test(c));
            const host = document.createElement('div');
            host.id = 'tfx7-probe';
            host.style.cssText = 'position:fixed;left:0;top:0;z-index:2147483647;background:#fff;' +
                'padding:16px;display:grid;grid-template-columns:120px 120px;row-gap:16px;column-gap:24px';
            const sizes = ['select-xs','select-sm','select-md','select-lg','select-xl'];
            const make = (size, text, id) => {
                const s = document.createElement('select');
                s.className = [...base, size].join(' ');
                s.id = id;
                s.style.cssText = 'width:120px;min-width:120px;max-width:120px';
                const o = document.createElement('option');
                o.textContent = text;
                s.appendChild(o);
                return s;
            };
            for (const size of sizes) {
                host.append(
                    make(size, 'Any Criticality level for every job', `tfx7-long-${size}`),
                    make(size, '', `tfx7-empty-${size}`),
                );
            }
            document.body.appendChild(host);
            return { base: base.join(' '), appearance: getComputedStyle(real).appearance };
        })()"#,
    )
    .await;
    assert!(
        setup["base"]
            .as_str()
            .is_some_and(|classes| classes.contains("select")),
        "the probe must copy the real filter select's classes: {setup}"
    );
    let parked = chromiumoxide::cdp::browser_protocol::input::DispatchMouseEventParams::builder()
        .r#type(chromiumoxide::cdp::browser_protocol::input::DispatchMouseEventType::MouseMoved)
        .x(1200.0)
        .y(760.0)
        .build()
        .expect("park-pointer params");
    harness
        .page()
        .execute(parked)
        .await
        .expect("park the pointer away from the probe");
    tokio::time::sleep(Duration::from_millis(200)).await;

    // The largest per-channel difference between two same-size PNGs.
    // Byte equality is too strict: the arrow's anti-aliasing differs by 1/255
    // between two otherwise identical selects (measured, ldui-tfx7), while a
    // glyph pixel against the fill differs by well over 100. A MEAN-based
    // score is too loose: a few pixels of a letter vanish in a 25x26 strip.
    fn max_channel_diff(a: &[u8], b: &[u8]) -> u8 {
        let a = image::load_from_memory(a).expect("decode strip").to_rgba8();
        let b = image::load_from_memory(b).expect("decode strip").to_rgba8();
        assert_eq!(
            a.dimensions(),
            b.dimensions(),
            "strips must be the same size"
        );
        a.pixels()
            .zip(b.pixels())
            .flat_map(|(p, q)| (0..3).map(move |c| p.0[c].abs_diff(q.0[c])))
            .max()
            .unwrap_or(0)
    }
    /// Above anti-aliasing noise, far below any glyph-on-fill contrast.
    const TEXT_DIFF: u8 = 48;

    // On a mismatch, keep both strips so the failure carries its evidence.
    fn keep_evidence(name: &str, long: &[u8], empty: &[u8]) -> String {
        let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("tfx7");
        let _ = std::fs::create_dir_all(&dir);
        let long_path = dir.join(format!("{name}-long.png"));
        let empty_path = dir.join(format!("{name}-empty.png"));
        let _ = std::fs::write(&long_path, long);
        let _ = std::fs::write(&empty_path, empty);
        format!("{} / {}", long_path.display(), empty_path.display())
    }

    async fn strip(harness: &pixelproof_web::Harness, id: &str) -> (Vec<u8>, Value) {
        let geometry = eval_json(
            harness,
            &format!(
                r#"(() => {{
                    const s = document.getElementById('{id}');
                    const r = s.getBoundingClientRect();
                    const cs = getComputedStyle(s);
                    const pr = parseFloat(cs.paddingRight);
                    const bw = parseFloat(cs.borderRightWidth);
                    return {{
                        x: Math.ceil(r.right - pr + 1),
                        y: Math.ceil(r.top + 3),
                        w: Math.floor(pr - bw - 2),
                        h: Math.floor(r.height - 6),
                        overflow: cs.overflow,
                        clipMargin: cs.overflowClipMargin,
                    }};
                }})()"#
            ),
        )
        .await;
        let rect = pixelproof_web::Rect {
            x: geometry["x"].as_f64().expect("x") as f32,
            y: geometry["y"].as_f64().expect("y") as f32,
            w: geometry["w"].as_f64().expect("w") as f32,
            h: geometry["h"].as_f64().expect("h") as f32,
        };
        let png = harness
            .screenshot_region(rect)
            .await
            .expect("capture the trailing-padding strip");
        (png, geometry)
    }

    for size in SIZES {
        let (long, long_geometry) = strip(&harness, &format!("tfx7-long-{size}")).await;
        let (empty, _) = strip(&harness, &format!("tfx7-empty-{size}")).await;
        assert_eq!(
            long_geometry["overflow"],
            json!("clip"),
            "{size}: the select clips its label: {long_geometry}"
        );
        let (_, empty_geometry) = strip(&harness, &format!("tfx7-empty-{size}")).await;
        let diff = max_channel_diff(&long, &empty);
        assert!(
            diff <= TEXT_DIFF,
            "{size}: a label wider than the column painted into the arrow's padding \
             (max channel diff {diff} > {TEXT_DIFF} vs an empty select): long={long_geometry} \
             empty={empty_geometry} evidence={} setup={setup}",
            keep_evidence(size, &long, &empty)
        );
    }

    // Negative control: daisyUI's stock clipping (padding box) must be SEEN
    // painting text into the strip, or the comparison above proves nothing.
    eval_json(
        &harness,
        r#"(() => {
            const s = document.getElementById('tfx7-long-select-xs');
            s.style.overflow = 'hidden';
            s.style.overflowClipMargin = '0px';
            return true;
        })()"#,
    )
    .await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    let (stock_long, stock_geometry) = strip(&harness, "tfx7-long-select-xs").await;
    let (stock_empty, _) = strip(&harness, "tfx7-empty-select-xs").await;
    let stock_diff = max_channel_diff(&stock_long, &stock_empty);
    assert!(
        stock_diff > TEXT_DIFF,
        "negative control: with padding-box clipping the long label must paint into the strip, \
         otherwise this detector cannot see text: {stock_geometry} setup={setup}"
    );

    eval_json(
        &harness,
        "(() => { document.getElementById('tfx7-probe').remove(); return true; })()",
    )
    .await;
    assert_no_browser_errors(&harness, "select arrow clearance at every size").await;
}

/// ldui-ova3: the native arrow occupies the select's trailing padding. The
/// framework control must leave readable text width for bounded Auto labels,
/// including a three-digit fitted capacity, without changing selection state.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn auto_page_size_labels_leave_native_arrow_clearance() {
    let harness = harness_at("/components/entity-table-viewport-fit").await;
    wait_for_selector(&harness, "#viewport-fit-page-size").await;
    begin_browser_error_capture(&harness).await;

    choose_page_size_with_keyboard(&harness, "25").await;
    let fixed = page_size_agreement_snapshot(&harness).await;
    assert_eq!(fixed["mode"], json!("fixed"), "{fixed}");
    assert_eq!(fixed["controlValue"], json!("25"), "{fixed}");
    assert_eq!(fixed["effective"], json!(25), "{fixed}");

    choose_page_size_with_keyboard(&harness, "auto").await;
    let automatic = page_size_agreement_snapshot(&harness).await;
    assert_eq!(automatic["mode"], json!("auto"), "{automatic}");
    assert_eq!(automatic["controlValue"], json!("auto"), "{automatic}");
    assert_one_page_size_everywhere(&automatic, "keyboard-selected Auto");

    let clearance =
        page_size_label_clearance(&harness, &["Auto (9)", "Auto (11)", "Auto (100)"]).await;
    for label in clearance["labels"].as_array().expect("measured labels") {
        assert!(
            label["clearance"]
                .as_f64()
                .is_some_and(|clearance| clearance >= 4.0),
            "page-size label must retain at least 4px before the native-arrow padding: {clearance}"
        );
    }

    click(&harness, "[data-testid='viewport-fit-three-digits']").await;
    click(&harness, "[data-testid='viewport-fit-locale']").await;
    let localized = page_size_agreement_snapshot(&harness).await;
    assert!(
        localized["effective"].as_u64().unwrap() >= 100,
        "fixture must exercise an actual three-digit Auto capacity: {localized}"
    );
    let label = localized["controlLabel"]
        .as_str()
        .expect("localized selected label")
        .trim();
    assert!(
        label.starts_with("Automático ("),
        "actual selected option must use localized copy: {localized}"
    );
    let localized_clearance = page_size_label_clearance(&harness, &[label]).await;
    assert!(
        localized_clearance["labels"][0]["clearance"]
            .as_f64()
            .is_some_and(|gap| gap >= 4.0),
        "localized three-digit label clips beneath native arrow: {localized_clearance}"
    );
    click(&harness, "[data-testid='viewport-fit-locale']").await;

    let negative_control = eval_json(
        &harness,
        r#"(() => {
            const select = document.querySelector('#viewport-fit-page-size');
            const original = select.style.width;
            const originalMinWidth = select.style.minWidth;
            // The new minimum is itself a guard. Remove it for this deliberate
            // regression so the injected 80px width actually reaches the DOM.
            select.style.minWidth = '0px';
            select.style.width = '80px';
            const style = getComputedStyle(select);
            const canvas = document.createElement('canvas');
            const context = canvas.getContext('2d');
            context.font = style.font;
            const available = select.clientWidth
                - Number.parseFloat(style.paddingInlineStart)
                - Number.parseFloat(style.paddingInlineEnd);
            const caught = available - context.measureText('Auto (100)').width < 4;
            select.style.width = original;
            select.style.minWidth = originalMinWidth;
            return caught;
        })()"#,
    )
    .await;
    assert_eq!(
        negative_control,
        json!(true),
        "the clearance oracle must catch and revert the former 80px control"
    );

    let restored = page_size_agreement_snapshot(&harness).await;
    assert_eq!(restored["mode"], json!("auto"), "{restored}");
    assert_eq!(restored["controlValue"], json!("auto"), "{restored}");
    assert_no_browser_errors(&harness, "EntityTable page-size arrow clearance").await;
}

/// ldui-5p06: with 17 rows, a control reading `25` may never sit over a
/// five-row body advertising four pages. Auto is an explicit choice that names
/// its own fitted count; a numeric choice renders that many rows.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn seventeen_rows_cannot_show_twenty_five_while_rendering_five() {
    let harness = harness_at("/components/entity-table-viewport-fit").await;
    wait_for_selector(
        &harness,
        "#entity-viewport-fit-fixture [data-entity-table-grid] tbody tr",
    )
    .await;
    begin_browser_error_capture(&harness).await;
    click(&harness, "[data-testid='viewport-fit-rows-17']").await;
    click(&harness, "[data-testid='viewport-fit-short']").await;
    tokio::time::sleep(Duration::from_millis(400)).await;

    // Auto: the control says so, and names the rows it fitted.
    let auto = page_size_agreement_snapshot(&harness).await;
    assert_eq!(auto["mode"], json!("auto"), "{auto}");
    assert_eq!(auto["summaryTotal"], json!(17), "{auto}");
    assert_eq!(
        auto["optionValues"],
        json!(["auto", "25", "50", "100"]),
        "viewport-fit tables offer Auto as a first-class choice: {auto}"
    );
    assert_one_page_size_everywhere(&auto, "auto fit over 17 rows");
    assert!(
        auto["controlLabel"]
            .as_str()
            .is_none_or(|label| label.trim() != "25"),
        "the control must never read a bare 25 while auto-fitting: {auto}"
    );

    // Explicit 25 over 17 rows: every row renders, on exactly one page.
    choose_page_size(&harness, "25").await;
    let fixed = page_size_agreement_snapshot(&harness).await;
    assert_eq!(fixed["mode"], json!("fixed"), "{fixed}");
    assert_eq!(fixed["effective"], json!(25), "{fixed}");
    assert_eq!(
        fixed["rows"],
        json!(17),
        "choosing 25 must render all 17 rows, not a fitted five: {fixed}"
    );
    assert_eq!(
        fixed["lastAdvertisedPage"],
        json!(1),
        "17 rows at 25 per page is one page, never four: {fixed}"
    );
    assert_eq!(fixed["nextDisabled"], json!(true), "{fixed}");
    assert_eq!(fixed["summary"], json!("Showing 1-17 of 17"), "{fixed}");
    assert_one_page_size_everywhere(&fixed, "explicit 25 over 17 rows");

    // A resize must not disturb an explicit choice.
    click(&harness, "[data-testid='viewport-fit-tall']").await;
    tokio::time::sleep(Duration::from_millis(350)).await;
    let after_resize = page_size_agreement_snapshot(&harness).await;
    assert_eq!(after_resize["mode"], json!("fixed"), "{after_resize}");
    assert_eq!(after_resize["effective"], json!(25), "{after_resize}");
    assert_one_page_size_everywhere(&after_resize, "explicit 25 after a resize");

    // Back to Auto, then across two desktop heights: the control's VALUE is
    // stable (so the selection never moves under the user) while the fitted
    // count and every surface reading it move together.
    choose_page_size(&harness, "auto").await;
    let tall = page_size_agreement_snapshot(&harness).await;
    assert_eq!(tall["mode"], json!("auto"), "{tall}");
    assert_one_page_size_everywhere(&tall, "auto fit at the tall height");

    click(&harness, "[data-testid='viewport-fit-default']").await;
    tokio::time::sleep(Duration::from_millis(350)).await;
    let default_height = page_size_agreement_snapshot(&harness).await;
    assert_eq!(default_height["mode"], json!("auto"), "{default_height}");
    assert_eq!(
        default_height["controlValue"], tall["controlValue"],
        "a resize must not move the control's selected value: {default_height}"
    );
    assert_one_page_size_everywhere(&default_height, "auto fit at the default height");

    assert_no_browser_errors(&harness, "EntityTable resolved page size").await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn viewport_fit_paging_remeasures_without_persisting_or_nesting_scroll() {
    let harness = harness_at("/components/entity-table-viewport-fit").await;
    wait_for_selector(
        &harness,
        "#entity-viewport-fit-fixture [data-entity-table-grid] tbody tr",
    )
    .await;
    begin_browser_error_capture(&harness).await;
    tokio::time::sleep(Duration::from_millis(250)).await;

    let initial = viewport_fit_snapshot(&harness).await;
    assert_eq!(initial["configured"], json!(25));
    assert!(
        initial["effective"]
            .as_u64()
            .is_some_and(|rows| (3..25).contains(&rows)),
        "initial fit: {initial}"
    );
    assert_eq!(initial["rows"], initial["effective"]);
    assert_eq!(initial["regionScrolls"], json!(false));
    assert_eq!(initial["verticalScrollers"], json!(0));
    assert_eq!(initial["clippedLastRow"], json!(false));

    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const root = document.querySelector('#entity-viewport-fit-fixture [data-entity-table]');
                const original = root.dataset.entityEffectivePageSize;
                root.dataset.entityEffectivePageSize = '0';
                const caught = root.querySelectorAll('tbody tr').length !== Number(root.dataset.entityEffectivePageSize);
                root.dataset.entityEffectivePageSize = original;
                return caught && Number(root.dataset.entityEffectivePageSize) > 0;
            })()"#,
        )
        .await,
        json!(true),
        "the row-count/effective-capacity oracle must catch and revert a corrupted marker"
    );

    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                for (let index = 0; index < 20; index += 1) {
                    const next = document.querySelector('[data-entity-page="next"]');
                    if (next.disabled) break;
                    next.click();
                }
                return true;
            })()"#,
        )
        .await,
        json!(true)
    );
    tokio::time::sleep(Duration::from_millis(100)).await;
    let last_small_page = viewport_fit_snapshot(&harness).await;
    assert_eq!(
        last_small_page["currentPage"],
        last_small_page["totalPages"]
    );

    click(&harness, "[data-testid='viewport-fit-tall']").await;
    tokio::time::sleep(Duration::from_millis(250)).await;
    let tall = viewport_fit_snapshot(&harness).await;
    assert!(
        tall["effective"].as_u64() > initial["effective"].as_u64(),
        "tall fit did not grow: initial={initial}, tall={tall}"
    );
    assert!(tall["rows"].as_u64().is_some_and(|rows| rows > 0));
    assert_eq!(tall["currentPage"], tall["totalPages"]);
    assert_eq!(tall["configured"], json!(25));
    assert_eq!(tall["regionScrolls"], json!(false));
    assert_eq!(tall["clippedLastRow"], json!(false));

    harness
        .set_viewport(ViewportSize::new(390, 844))
        .await
        .expect("set compact viewport for fit recomputation");
    click(&harness, "[data-testid='viewport-fit-locale']").await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    let localized = viewport_fit_snapshot(&harness).await;
    assert!(
        localized["rowsPerPageLabel"]
            .as_str()
            .is_some_and(|label| label.contains("viewport is too short"))
    );
    assert_eq!(localized["configured"], json!(25));
    assert_eq!(
        localized["pageOverflow"],
        json!(false),
        "localized fit overflowed the page: {localized}"
    );
    assert_eq!(
        localized["clippedLastRow"],
        json!(false),
        "localized fit clipped its last row: {localized}"
    );

    click(&harness, "[data-entity-column-chooser]").await;
    click(&harness, "[role='menu'] [data-entity-column='status']").await;
    tokio::time::sleep(Duration::from_millis(250)).await;
    let hidden_column = viewport_fit_snapshot(&harness).await;
    assert_eq!(hidden_column["configured"], json!(25));
    assert_eq!(
        hidden_column["pageOverflow"],
        json!(false),
        "hidden-column fit overflowed the page: {hidden_column}"
    );
    assert_eq!(hidden_column["clippedLastRow"], json!(false));

    for _ in 0..100 {
        if eval_json(
            &harness,
            "document.querySelector('[data-entity-page=\"previous\"]').disabled",
        )
        .await
            == json!(true)
        {
            break;
        }
        click(&harness, "[data-entity-page='previous']").await;
    }
    assert_eq!(
        eval_json(
            &harness,
            "document.querySelector('[data-entity-page=\"previous\"]').disabled"
        )
        .await,
        json!(true)
    );
    click(&harness, "[data-testid='viewport-fit-short']").await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    let short = viewport_fit_snapshot(&harness).await;
    assert_eq!(short["effective"], json!(25));
    assert_eq!(short["configured"], json!(25));
    assert_eq!(short["rows"], json!(25));
    assert_eq!(short["regionScrolls"], json!(true));
    assert_eq!(short["verticalScrollers"], json!(1));
    assert_eq!(short["pageOverflow"], json!(false));

    tokio::time::sleep(Duration::from_millis(300)).await;
    let settled = viewport_fit_snapshot(&harness).await;
    assert_eq!(
        settled["effective"], short["effective"],
        "fit capacity oscillated: short={short}, settled={settled}"
    );
    assert_eq!(settled["currentPage"], short["currentPage"]);

    assert_no_browser_errors(&harness, "EntityTable viewport-fit paging").await;
}

// This fixture declares four text-sortable columns and one action column.
// Expected rows below come from demo_rows' 72 records, independent of the
// component's sorting/projection implementation.
async fn assert_responsive_sort_state(
    harness: &pixelproof_web::Harness,
    clauses: &[(&str, &str)],
    compact: bool,
) {
    let expected_sort: Vec<_> = clauses
        .iter()
        .map(|(column, direction)| json!({ "column": column, "direction": direction }))
        .collect();
    assert_eq!(
        oracle(harness).await["state"]["entity_table.preferences"]["sort"],
        json!(expected_sort)
    );
    let mut expected_indices: Vec<usize> = (0..72).collect();
    expected_indices.sort_by(|left, right| {
        for &(column, direction) in clauses {
            let order = match column {
                "client" => left.cmp(right),
                "status" => left.is_multiple_of(3).cmp(&right.is_multiple_of(3)),
                _ => panic!("unexpected fixture sort: {column}"),
            };
            let order = if direction == "descending" {
                order.reverse()
            } else {
                order
            };
            if !order.is_eq() {
                return order;
            }
        }
        left.cmp(right)
    });
    let keys = eval_json(
        harness,
        r#"Array.from(document.querySelectorAll('[data-entity-table-grid] tbody tr[data-entity-row-key]')).map(row => row.dataset.entityRowKey)"#,
    )
    .await;
    let count = keys.as_array().unwrap().len();
    assert!(count > 0);
    let expected_keys: Vec<_> = expected_indices[..count]
        .iter()
        .map(|index| format!("office-mx-{index:03}"))
        .collect();
    assert_eq!(
        keys,
        json!(expected_keys),
        "sort must also reset to page one"
    );

    let mut summary_clauses = Vec::new();
    for (column, header) in [
        ("client", "Client"),
        ("status", "Status"),
        ("case_type", "Case type"),
        ("received", "Received"),
    ] {
        let prefix = if compact { "compact-sort" } else { "sort" };
        let state = eval_json(
            harness,
            &format!(
                r#"(() => {{
                    const button = document.querySelector('[data-entity-{prefix}-column="{column}"]');
                    const desktop = document.querySelector('[data-entity-sort-column="{column}"]');
                    const owner = {compact} ? button : button.closest('th');
                    return {{
                        visible: button.checkVisibility({{visibilityProperty:true}}),
                        direction: owner.getAttribute('data-entity-{prefix}-direction'),
                        priority: owner.getAttribute('data-entity-{prefix}-priority'),
                        indicator: button.querySelector('[data-entity-{prefix}-indicator]').textContent.trim(),
                        label: button.getAttribute('aria-label'),
                        desktopLabel: desktop.getAttribute('aria-label'),
                        buttonAriaSort: button.getAttribute('aria-sort'),
                        headerAriaSort: desktop.closest('th').getAttribute('aria-sort'),
                    }};
                }})()"#,
            ),
        )
        .await;
        assert_eq!(state["visible"], true, "{column}: {state}");
        assert_eq!(state["buttonAriaSort"], Value::Null);
        assert_eq!(state["label"], state["desktopLabel"]);
        if let Some(priority) = clauses.iter().position(|(id, _)| *id == column) {
            let direction = clauses[priority].1;
            let glyph = if direction == "ascending" {
                "▲"
            } else {
                "▼"
            };
            assert_eq!(state["direction"], direction);
            assert_eq!(state["priority"], (priority + 1).to_string());
            assert_eq!(state["indicator"], format!("{glyph}{}", priority + 1));
            assert_eq!(
                state["headerAriaSort"],
                if priority == 0 {
                    json!(direction)
                } else {
                    Value::Null
                }
            );
            assert!(state["label"].as_str().unwrap().contains(&format!(
                "{header}: Currently sorted {direction} at priority {} of {}",
                priority + 1,
                clauses.len()
            )));
            summary_clauses.push((
                priority,
                format!("priority {}: {header} {direction}", priority + 1),
            ));
        } else {
            assert_eq!(state["direction"], Value::Null);
            assert_eq!(state["priority"], Value::Null);
            assert_eq!(state["indicator"], "↕");
            assert_eq!(state["headerAriaSort"], Value::Null);
            assert!(state["label"].as_str().unwrap().starts_with(&format!(
                "{header}: Not currently sorted. Activate to sort ascending as the only sort."
            )));
        }
    }
    summary_clauses.sort_by_key(|(priority, _)| *priority);
    let expected_summary = if summary_clauses.is_empty() {
        "System order".to_owned()
    } else {
        format!(
            "Sorted by {}",
            summary_clauses
                .into_iter()
                .map(|(_, clause)| clause)
                .collect::<Vec<_>>()
                .join(", then ")
        )
    };
    assert_eq!(
        eval_json(
            harness,
            "document.querySelector('[data-entity-sort-summary]').textContent.trim()",
        )
        .await,
        expected_summary
    );
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires release demo server (cargo xtask test-client-snapshot)"]
async fn compact_sort_controls_share_keyboard_state_and_preserve_desktop_headers() {
    let harness = harness_at("/components/client-snapshot-list").await;
    begin_browser_error_capture(&harness).await;
    harness
        .set_viewport(ViewportSize::new(1280, 800))
        .await
        .unwrap();
    wait_for_selector(
        &harness,
        "[data-entity-table-grid] tbody tr[data-entity-row-key]",
    )
    .await;
    tokio::time::sleep(Duration::from_millis(150)).await;
    let mut desktop_geometry = Vec::new();
    for column in ["client", "status", "case_type", "received"] {
        let selector = format!("[data-entity-sort-column='{column}']");
        desktop_geometry.push(common::table_header_focus::measure(&harness, &selector).await);
    }
    harness
        .set_viewport(ViewportSize::new(390, 844))
        .await
        .unwrap();
    wait_for_selector(&harness, "[data-entity-compact-sort-column='status']").await;
    let compact = eval_json(
        &harness,
        r#"(() => {
            const group = document.querySelector('[data-entity-compact-sort]');
            group.scrollIntoView({block:'center'});
            const summary = document.querySelector('[data-entity-sort-summary]');
            const buttons = [...group.querySelectorAll('[data-entity-compact-sort-column]')];
            return {
                ids: buttons.map(button => button.dataset.entityCompactSortColumn),
                visible: buttons.every(button => button.checkVisibility({visibilityProperty:true})),
                targets: buttons.every(button => {
                    const rect = button.getBoundingClientRect();
                    return rect.width >= 24 && rect.height >= 24;
                }),
                theadHidden: !document.querySelector('[data-entity-table-grid] thead').checkVisibility({visibilityProperty:true}),
                panelControls: document.querySelectorAll('[data-entity-responsive-filter-panel] [data-entity-filter-control]').length,
                headerControls: document.querySelectorAll('[data-entity-column-filter-row] [data-entity-filter-control]').length,
                labelled: group.getAttribute('role') === 'group' && group.getAttribute('aria-labelledby') === summary.id,
                uniqueSummary: !!summary.id && document.querySelectorAll('#' + CSS.escape(summary.id)).length === 1,
                live: summary.getAttribute('aria-live'),
                noOverflow: document.documentElement.scrollWidth <= document.documentElement.clientWidth,
                noDesktopHooks: !group.querySelector('[data-entity-sort-column], [data-entity-sort-indicator]'),
            };
        })()"#,
    )
    .await;
    assert_eq!(
        compact,
        json!({
            "ids": ["client", "status", "case_type", "received"],
            "visible": true,
            "targets": true,
            "theadHidden": true,
            "panelControls": 3,
            "headerControls": 0,
            "labelled": true,
            "uniqueSummary": true,
            "live": "polite",
            "noOverflow": true,
            "noDesktopHooks": true,
        })
    );
    assert_responsive_sort_state(&harness, &[], true).await;
    common::axe::assert_axe_clean(&harness, None, "compact sort controls at 390px").await;
    common::axe::assert_contrast_clean(
        &harness,
        Some("[data-entity-compact-sort]"),
        "compact sort controls at 390px",
    )
    .await;

    // Begin on page two so the first sort also proves pagination reset.
    harness
        .page()
        .find_element("[data-entity-page='next']")
        .await
        .unwrap()
        .focus()
        .await
        .unwrap();
    harness.press_key_sequence(&[Key::Enter]).await.unwrap();
    assert_eq!(
        eval_json(
            &harness,
            "document.querySelector('[data-entity-page=\"2\"]').getAttribute('aria-current')",
        )
        .await,
        "page"
    );
    harness
        .page()
        .find_element("[data-entity-compact-sort-column='status']")
        .await
        .unwrap()
        .focus()
        .await
        .unwrap();
    harness.press_key_sequence(&[Key::Enter]).await.unwrap();
    assert_responsive_sort_state(&harness, &[("status", "ascending")], true).await;
    harness
        .page()
        .find_element("[data-entity-compact-sort-column='client']")
        .await
        .unwrap()
        .focus()
        .await
        .unwrap();
    for direction in ["ascending", "descending"] {
        shift_enter(&harness).await;
        assert_responsive_sort_state(
            &harness,
            &[("status", "ascending"), ("client", direction)],
            true,
        )
        .await;
    }
    shift_enter(&harness).await;
    assert_responsive_sort_state(&harness, &[("status", "ascending")], true).await;
    harness
        .page()
        .find_element("[data-entity-compact-sort-column='status']")
        .await
        .unwrap()
        .focus()
        .await
        .unwrap();
    harness.press_key_sequence(&[Key::Enter]).await.unwrap();
    assert_responsive_sort_state(&harness, &[("status", "descending")], true).await;
    harness.press_key_sequence(&[Key::Space]).await.unwrap();
    assert_responsive_sort_state(&harness, &[], true).await;
    harness.press_key_sequence(&[Key::Enter]).await.unwrap();
    harness
        .page()
        .find_element("[data-entity-compact-sort-column='client']")
        .await
        .unwrap()
        .focus()
        .await
        .unwrap();
    shift_enter(&harness).await;

    harness
        .set_viewport(ViewportSize::new(1280, 800))
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(
        eval_json(
            &harness,
            "document.querySelectorAll('[data-entity-compact-sort]').length",
        )
        .await,
        0
    );
    assert_responsive_sort_state(
        &harness,
        &[("status", "ascending"), ("client", "ascending")],
        false,
    )
    .await;
    for (column, before) in ["client", "status", "case_type", "received"]
        .into_iter()
        .zip(desktop_geometry)
    {
        let selector = format!("[data-entity-sort-column='{column}']");
        let after = common::table_header_focus::measure(&harness, &selector).await;
        for dimension in ["width", "height"] {
            assert_eq!(before[dimension], after[dimension], "{column} {dimension}");
        }
    }
    mark_entity_table_geometry(&harness).await;
    click(&harness, "[data-entity-sort-column='client']").await;
    assert_responsive_sort_state(&harness, &[("client", "descending")], false).await;
    assert_entity_table_geometry_unchanged(
        &compare_entity_table_geometry(&harness).await,
        "desktop sort after compact round trip",
    );
    harness
        .set_viewport(ViewportSize::new(390, 844))
        .await
        .unwrap();
    wait_for_selector(&harness, "[data-entity-compact-sort-column='client']").await;
    assert_responsive_sort_state(&harness, &[("client", "descending")], true).await;

    // Visibility and order come from the same descriptors as the header.
    click(&harness, "[data-entity-column-chooser]").await;
    click(&harness, "[role='menu'] [data-entity-column='received']").await;
    click(
        &harness,
        "[data-entity-column-order='status'][data-entity-column-move='later']",
    )
    .await;
    assert_eq!(
        eval_json(
            &harness,
            "Array.from(document.querySelectorAll('[data-entity-compact-sort-column]')).map(button => button.dataset.entityCompactSortColumn)",
        )
        .await,
        json!(["client", "case_type", "status"])
    );
    assert_no_browser_errors(&harness, "compact and desktop sort parity").await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn controlled_preferences_reorder_columns_and_compose_sort_clauses() {
    let harness = harness_at("/components/client-snapshot-list").await;
    begin_browser_error_capture(&harness).await;
    let storage_sentinel = eval_json(
        &harness,
        r#"(() => {
            const value = JSON.stringify({
                schema_version: 1,
                page_size: 100,
                sort: [{ column: 'client', direction: 'descending' }],
                column_order: ['actions', 'received', 'case_type', 'status', 'client'],
                hidden_columns: ['status'],
                column_widths: { client: 777 },
            });
            localStorage.setItem('ldui-entity-table:client-snapshot-demo', value);
            return value;
        })()"#,
    )
    .await;
    harness
        .navigate("/components/client-snapshot-list?pp-freeze=1")
        .await
        .expect("reload controlled EntityTable with a storage sentinel");
    wait_for_selector(&harness, "[data-entity-table-grid] tbody tr").await;
    let controlled_mount = eval_json(
        &harness,
        r#"(() => ({
            pageSize: document.querySelector('[data-entity-table] [data-entity-page-size-control] select').value,
            headers: Array.from(document.querySelectorAll('[data-entity-table-grid] thead tr:first-child th')).map(th => th.dataset.entityColumn),
            stored: localStorage.getItem('ldui-entity-table:client-snapshot-demo'),
        }))()"#,
    )
    .await;
    assert_eq!(controlled_mount["pageSize"], json!("25"));
    assert_eq!(
        controlled_mount["headers"],
        json!(["client", "status", "case_type", "received", "actions"]),
        "controlled mount must not read the reversed hidden-column sentinel: {controlled_mount}"
    );
    assert_eq!(
        controlled_mount["stored"], storage_sentinel,
        "controlled mount must not overwrite the storage sentinel"
    );
    assert_eq!(
        eval_json(
            &harness,
            "localStorage.removeItem('ldui-entity-table:client-snapshot-demo'); true",
        )
        .await,
        json!(true)
    );

    click(&harness, "[data-entity-column-chooser]").await;
    let move_later = "[data-entity-column-order='status'][data-entity-column-move='later']";
    harness
        .page()
        .find_element(move_later)
        .await
        .expect("find Status move-later control")
        .focus()
        .await
        .expect("focus Status move-later control");
    harness
        .press_key_sequence(&[Key::Enter])
        .await
        .expect("keyboard-reorder Status column");
    tokio::time::sleep(Duration::from_millis(100)).await;

    let reordered = eval_json(
        &harness,
        r#"(() => ({
            headers: Array.from(document.querySelectorAll('[data-entity-table-grid] thead tr:first-child th')).map(th => th.dataset.entityColumn),
            moveControls: document.querySelectorAll('[data-entity-column-move]').length,
            focusRetained: document.activeElement?.matches("[data-entity-column-order='status'][data-entity-column-move='later']") ?? false,
            firstEarlierDisabled: document.querySelector("[data-entity-column-order='client'][data-entity-column-move='earlier']").disabled,
            lastLaterDisabled: document.querySelector("[data-entity-column-order='actions'][data-entity-column-move='later']").disabled,
        }))()"#,
    )
    .await;
    assert_eq!(
        reordered,
        json!({
            "headers": ["client", "case_type", "status", "received", "actions"],
            "moveControls": 10,
            "focusRetained": true,
            "firstEarlierDisabled": true,
            "lastLaterDisabled": true,
        })
    );
    let state = oracle(&harness).await;
    assert_eq!(
        state["state"]["entity_table.preferences"]["column_order"],
        json!(["client", "case_type", "status", "received", "actions"]),
        "controlled preference oracle after reorder: {state}"
    );

    let received_later = "[data-entity-column-order='received'][data-entity-column-move='later']";
    harness
        .page()
        .find_element(received_later)
        .await
        .expect("find Received move-later control")
        .focus()
        .await
        .expect("focus Received move-later control");
    harness
        .press_key_sequence(&[Key::Enter])
        .await
        .expect("move Received to the final position");
    tokio::time::sleep(Duration::from_millis(100)).await;
    let boundary_focus = eval_json(
        &harness,
        r#"(() => ({
            order: Array.from(document.querySelectorAll('[data-entity-column-order]')).filter(el => el.tagName === 'LI').map(el => el.dataset.entityColumnOrder),
            focusMovedToEnabledOpposite: document.activeElement?.matches("[data-entity-column-order='received'][data-entity-column-move='earlier']") ?? false,
            boundaryLaterDisabled: document.querySelector("[data-entity-column-order='received'][data-entity-column-move='later']").disabled,
        }))()"#,
    )
    .await;
    assert_eq!(
        boundary_focus,
        json!({
            "order": ["client", "case_type", "status", "actions", "received"],
            "focusMovedToEnabledOpposite": true,
            "boundaryLaterDisabled": true,
        }),
        "boundary move must retain focus on an enabled control: {boundary_focus}"
    );
    harness
        .press_key_sequence(&[Key::Enter])
        .await
        .expect("move Received back from the final position");
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => ({
                order: Array.from(document.querySelectorAll('[data-entity-column-order]')).filter(el => el.tagName === 'LI').map(el => el.dataset.entityColumnOrder),
                focusRetained: document.activeElement?.matches("[data-entity-column-order='received'][data-entity-column-move='earlier']") ?? false,
                label: document.activeElement?.getAttribute('aria-label'),
            }))()"#,
        )
        .await,
        json!({
            "order": ["client", "case_type", "status", "received", "actions"],
            "focusRetained": true,
            "label": "Move Received earlier from position 4 of 5",
        })
    );

    let client_separator = "th[data-entity-column='client'] [role='separator']";
    harness
        .page()
        .find_element(client_separator)
        .await
        .expect("find Client column separator")
        .focus()
        .await
        .expect("focus Client column separator");
    tokio::time::sleep(Duration::from_millis(50)).await;
    let resize_before = eval_json(
        &harness,
        r#"(() => {
            const handle = document.querySelector("th[data-entity-column='client'] [role='separator']");
            return {
                active: document.activeElement === handle,
                tabindex: handle.getAttribute('tabindex'),
                min: handle.getAttribute('aria-valuemin'),
                max: handle.getAttribute('aria-valuemax'),
                now: Number(handle.getAttribute('aria-valuenow')),
                width: Math.round(handle.parentElement.getBoundingClientRect().width),
                opacity: getComputedStyle(handle).opacity,
            };
        })()"#,
    )
    .await;
    assert_eq!(resize_before["active"], json!(true));
    assert_eq!(resize_before["tabindex"], json!("0"));
    assert_eq!(resize_before["min"], json!("240"));
    assert_eq!(resize_before["max"], json!("1200"));
    assert_eq!(resize_before["now"], resize_before["width"]);
    assert_eq!(resize_before["opacity"], json!("1"));
    // ldui-lhcf (4iiz-Office audit): the focused handle's ring needs 3:1
    // against the navy header around it and its own focused fill; primary
    // measured 1.42:1 there. The old primary ring, put back inline, must fail.
    let ring = common::focus_ring::ring(&harness, client_separator).await;
    assert_eq!(ring["focused"], json!(true), "{ring}");
    assert_ne!(ring["style"], json!("none"), "no ring drawn: {ring}");
    assert!(
        ring["outer"].as_f64() >= Some(3.0) && ring["inner"].as_f64() >= Some(3.0),
        "the resize handle's ring is too faint on the header: {ring}"
    );
    eval_json(
        &harness,
        &format!(
            "document.querySelector(\"{client_separator}\").style.outlineColor = 'var(--color-primary)', true"
        ),
    )
    .await;
    let primary_ring = common::focus_ring::ring(&harness, client_separator).await;
    assert!(
        primary_ring["outer"].as_f64() < Some(3.0),
        "a primary ring was not faint here, so the ring check proves nothing: {primary_ring}"
    );
    eval_json(
        &harness,
        &format!(
            "document.querySelector(\"{client_separator}\").style.removeProperty('outline-color'), true"
        ),
    )
    .await;
    harness
        .press_key_sequence(&[Key::ArrowRight])
        .await
        .expect("keyboard-resize Client column");
    tokio::time::sleep(Duration::from_millis(100)).await;
    let resize_after = eval_json(
        &harness,
        r#"(() => {
            const handle = document.querySelector("th[data-entity-column='client'] [role='separator']");
            return {
                active: document.activeElement === handle,
                now: Number(handle.getAttribute('aria-valuenow')),
                width: Math.round(handle.parentElement.getBoundingClientRect().width),
                stored: localStorage.getItem('ldui-entity-table:client-snapshot-demo'),
            };
        })()"#,
    )
    .await;
    assert_eq!(resize_after["active"], json!(true));
    assert_eq!(resize_after["now"], resize_after["width"]);
    assert_eq!(resize_after["stored"], Value::Null);
    assert_eq!(
        resize_after["now"].as_u64(),
        resize_before["now"].as_u64().map(|width| width + 16),
        "ArrowRight must grow the controlled width by one keyboard step: before={resize_before}, after={resize_after}"
    );
    let state = oracle(&harness).await;
    assert_eq!(
        state["state"]["entity_table.preferences"]["column_widths"]["client"], resize_after["now"],
        "keyboard resize must emit the controlled replacement: {state}"
    );

    let geometry_baseline = mark_entity_table_geometry(&harness).await;
    assert_eq!(
        geometry_baseline["headers"], geometry_baseline["cells"],
        "EntityTable header/body tracks must be one-to-one: {geometry_baseline}"
    );

    harness
        .page()
        .find_element("[data-entity-sort-column='status']")
        .await
        .expect("find Status sort control")
        .focus()
        .await
        .expect("focus Status sort control");
    harness
        .press_key_sequence(&[Key::Enter])
        .await
        .expect("keyboard-sort Status ascending");
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_entity_table_geometry_unchanged(
        &compare_entity_table_geometry(&harness).await,
        "EntityTable Enter sort",
    );
    mark_entity_table_geometry(&harness).await;
    shift_click(&harness, "[data-entity-sort-column='client']").await;
    assert_entity_table_geometry_unchanged(
        &compare_entity_table_geometry(&harness).await,
        "EntityTable shift+pointer sort",
    );
    mark_entity_table_geometry(&harness).await;
    shift_click(&harness, "[data-entity-sort-column='client']").await;
    assert_entity_table_geometry_unchanged(
        &compare_entity_table_geometry(&harness).await,
        "EntityTable shift+pointer direction change",
    );
    let sorted = eval_json(
        &harness,
        r#"(() => {
            const status = document.querySelector("th[data-entity-column='status']");
            const client = document.querySelector("th[data-entity-column='client']");
            return {
                statusAria: status.getAttribute('aria-sort'),
                clientAria: client.getAttribute('aria-sort'),
                statusPriority: status.dataset.entitySortPriority,
                clientPriority: client.dataset.entitySortPriority,
                statusLabel: status.querySelector('button').getAttribute('aria-label'),
                clientLabel: client.querySelector('button').getAttribute('aria-label'),
                first: document.querySelector('[data-entity-table-grid] tbody tr').dataset.rowKey,
                stored: localStorage.getItem('ldui-entity-table:client-snapshot-demo'),
            };
        })()"#,
    )
    .await;
    assert_eq!(sorted["statusAria"], json!("ascending"));
    assert_eq!(sorted["clientAria"], Value::Null);
    assert_eq!(sorted["statusPriority"], json!("1"));
    assert_eq!(sorted["clientPriority"], json!("2"));
    assert!(
        sorted["statusLabel"]
            .as_str()
            .unwrap()
            .contains("Currently sorted ascending at priority 1 of 2")
    );
    assert!(
        sorted["clientLabel"]
            .as_str()
            .unwrap()
            .contains("Currently sorted descending at priority 2 of 2")
    );
    assert!(
        sorted["statusLabel"]
            .as_str()
            .unwrap()
            .contains("Activate to sort descending as the only sort")
    );
    assert!(
        sorted["statusLabel"]
            .as_str()
            .unwrap()
            .contains("Shift+activate to change priority 1 to descending")
    );
    assert!(
        sorted["clientLabel"]
            .as_str()
            .unwrap()
            .contains("Activate to restore system order")
    );
    assert!(
        sorted["clientLabel"]
            .as_str()
            .unwrap()
            .contains("Shift+activate to remove priority 2")
    );
    assert_eq!(sorted["first"], json!("office-mx-071"));
    assert_eq!(
        sorted["stored"],
        Value::Null,
        "controlled preferences must not write browser storage"
    );

    let state = oracle(&harness).await;
    assert_eq!(
        state["state"]["entity_table.preferences"]["sort"],
        json!([
            { "column": "status", "direction": "ascending" },
            { "column": "client", "direction": "descending" },
        ]),
        "controlled preference oracle after multi-sort: {state}"
    );
    assert_entity_projection_matches_wide_dom(&harness, "controlled multi-sort").await;

    harness
        .page()
        .find_element("[data-entity-sort-column='case_type']")
        .await
        .expect("find Case type sort control")
        .focus()
        .await
        .expect("focus Case type sort control");
    shift_enter(&harness).await;
    let state = oracle(&harness).await;
    assert_eq!(
        state["state"]["entity_table.preferences"]["sort"],
        json!([
            { "column": "status", "direction": "ascending" },
            { "column": "client", "direction": "descending" },
            { "column": "case_type", "direction": "ascending" },
        ]),
        "real Shift+Enter must append a sort clause: {state}"
    );
    shift_enter(&harness).await;
    shift_enter(&harness).await;
    let state = oracle(&harness).await;
    assert_eq!(
        state["state"]["entity_table.preferences"]["sort"],
        json!([
            { "column": "status", "direction": "ascending" },
            { "column": "client", "direction": "descending" },
        ]),
        "Shift+Enter must cycle and remove only the focused clause: {state}"
    );

    click(&harness, "[data-entity-column-chooser]").await;
    assert_eq!(
        eval_json(
            &harness,
            "document.querySelector('[data-entity-column-order]')?.offsetParent !== null",
        )
        .await,
        json!(true),
        "column chooser must be open for the accessibility audit"
    );
    common::axe::assert_axe_clean(&harness, None, "controlled-entity-table-multi-sort-chooser")
        .await;

    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const office = document.querySelector('[data-dataset-selector] select');
                office.value = 'office-in';
                office.dispatchEvent(new Event('change', { bubbles: true }));
                return true;
            })()"#,
        )
        .await,
        json!(true)
    );
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(
        eval_json(
            &harness,
            "document.querySelector('[data-entity-table-grid] tbody tr').dataset.rowKey",
        )
        .await,
        json!("office-in-071"),
        "dataset replacement must preserve the controlled multi-sort"
    );
    let state = oracle(&harness).await;
    assert_eq!(
        state["state"]["entity_table.preferences"]["column_order"],
        json!(["client", "case_type", "status", "received", "actions"]),
        "dataset replacement must preserve controlled column order: {state}"
    );
    assert_no_browser_errors(&harness, "controlled EntityTable preferences").await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn entity_table_toolbar_action_stays_adjacent_and_operable() {
    let harness = harness_at("/components/client-snapshot-list").await;
    begin_browser_error_capture(&harness).await;
    assert_entity_projection_matches_wide_dom(&harness, "initial toolbar mount").await;

    let inspect = |width: &'static str| {
        let harness = &harness;
        async move {
            eval_json(
                harness,
                &format!(
                r#"(() => {{
                    const root = document.querySelector('[data-entity-table]');
                    const action = root.querySelector('[data-testid="entity-toolbar-export"]');
                    const chooser = root.querySelector('[data-entity-column-chooser]');
                    const menu = root.querySelector('[role="menu"]');
                    const focusables = Array.from(root.querySelectorAll('select, button, [role="button"][tabindex="0"]'));
                    const actionBox = action.getBoundingClientRect();
                    const chooserBox = chooser.getBoundingClientRect();
                    return {{
                        width: {width},
                        actions: root.querySelectorAll('[data-testid="entity-toolbar-export"]').length,
                        label: action.getAttribute('aria-label'),
                        chooserTag: chooser.tagName.toLowerCase(),
                        chooserPresentation: chooser.dataset.entityColumnChooserPresentation,
                        chooserLabel: chooser.getAttribute('aria-label'),
                        chooserText: chooser.textContent.trim(),
                        chooserExpanded: chooser.getAttribute('aria-expanded'),
                        chooserForcedColors: chooser.className.includes('forced-colors:border'),
                        visible: actionBox.width > 0 && actionBox.height > 0,
                        withinViewport: actionBox.left >= 0 && actionBox.right <= document.documentElement.clientWidth,
                        chooserVisible: chooserBox.width > 0 && chooserBox.right <= document.documentElement.clientWidth,
                        menuVisible: menu.getBoundingClientRect().width > 0,
                        actionOrder: focusables.indexOf(action),
                        chooserOrder: focusables.indexOf(chooser),
                    }};
                }})()"#
                ),
            )
            .await
        }
    };

    harness
        .page()
        .find_element("[data-entity-column-chooser]")
        .await
        .expect("find column chooser")
        .focus()
        .await
        .expect("focus column chooser");
    harness
        .press_key_sequence(&[Key::Enter])
        .await
        .expect("keyboard-open column chooser");
    let wide = inspect("1280").await;
    assert_eq!(wide["actions"], json!(1));
    assert_eq!(wide["label"], json!("Export current rows"));
    assert_eq!(wide["chooserTag"], json!("button"));
    assert_eq!(wide["chooserPresentation"], json!("icon"));
    assert_eq!(wide["chooserLabel"], json!("Choose columns"));
    assert_eq!(wide["chooserText"], json!("⚙"));
    assert_eq!(wide["chooserExpanded"], json!("true"));
    assert_eq!(wide["chooserForcedColors"], json!(true));
    assert_eq!(wide["visible"], json!(true));
    assert_eq!(wide["withinViewport"], json!(true));
    assert_eq!(wide["chooserVisible"], json!(true));
    assert_eq!(wide["menuVisible"], json!(true));
    assert!(wide["actionOrder"].as_i64() < wide["chooserOrder"].as_i64());
    harness
        .press_key_sequence(&[Key::Escape])
        .await
        .expect("dismiss chooser with Escape");
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => ({
                expanded: document.querySelector('[data-entity-column-chooser]').getAttribute('aria-expanded'),
                focused: document.activeElement === document.querySelector('[data-entity-column-chooser]'),
                menuVisible: document.querySelector('[data-entity-column-chooser]').parentElement.querySelector('[role="menu"]').getBoundingClientRect().width > 0,
            }))()"#,
        )
        .await,
        json!({ "expanded": "false", "focused": true, "menuVisible": false })
    );
    harness
        .press_key_sequence(&[Key::Enter])
        .await
        .expect("reopen chooser before action");
    click(&harness, "[data-testid='entity-toolbar-export']").await;
    assert_eq!(
        eval_json(
            &harness,
            "document.querySelector('[data-testid=\"entity-toolbar-action-count\"]').textContent",
        )
        .await,
        json!("1")
    );
    let first_export = eval_json(
        &harness,
        r#"(() => ({
            counts: document.querySelector('[data-testid="entity-export-counts"]').textContent,
            firstKey: document.querySelector('[data-testid="entity-export-first-key"]').textContent,
        }))()"#,
    )
    .await;
    assert_eq!(first_export["counts"], json!("25/72"));
    assert_eq!(first_export["firstKey"], json!("office-mx-000"));
    let wide_projection =
        oracle(&harness).await["state"]["entity_table.display_projection"].clone();

    harness
        .set_viewport(ViewportSize::new(390, 844))
        .await
        .expect("set compact toolbar viewport");
    harness
        .page()
        .find_element("[data-entity-column-chooser]")
        .await
        .expect("find compact column chooser")
        .focus()
        .await
        .expect("focus compact column chooser");
    harness
        .press_key_sequence(&[Key::Enter])
        .await
        .expect("keyboard-open compact column chooser");
    let compact = inspect("390").await;
    assert_eq!(compact["actions"], json!(1));
    assert_eq!(compact["visible"], json!(true));
    assert_eq!(compact["withinViewport"], json!(true));
    assert_eq!(compact["chooserVisible"], json!(true));
    assert_eq!(compact["menuVisible"], json!(true));
    assert_eq!(compact["chooserExpanded"], json!("true"));
    assert!(compact["actionOrder"].as_i64() < compact["chooserOrder"].as_i64());
    click(&harness, "[data-testid='entity-toolbar-export']").await;
    assert_eq!(
        eval_json(
            &harness,
            "document.querySelector('[data-testid=\"entity-toolbar-action-count\"]').textContent",
        )
        .await,
        json!("2")
    );
    assert_eq!(
        oracle(&harness).await["state"]["entity_table.display_projection"],
        wide_projection,
        "compact presentation changed the export projection"
    );

    harness
        .set_viewport(ViewportSize::new(1280, 800))
        .await
        .expect("restore wide viewport for EntityColumn presentation");
    harness
        .navigate("/components/entity-table-presentation?pp-freeze=1")
        .await
        .expect("navigate to EntityColumn presentation fixture");
    wait_for_selector(
        &harness,
        "#entity-table-presentation-fixture [data-entity-row-key='presentation-1']",
    )
    .await;

    let inspect_presentation = || {
        eval_json(
            &harness,
            r#"(() => {
                const root = document.querySelector('#entity-table-presentation-fixture');
                const row = root.querySelector('[data-entity-row-key="presentation-1"]');
                const reference = row.querySelector('td[data-entity-column="reference"] [data-entity-text-overflow]');
                const narrative = row.querySelector('td[data-entity-column="narrative"] [data-entity-text-overflow]');
                const richCell = row.querySelector('td[data-entity-column="rich"]');
                const numberCell = row.querySelector('td[data-entity-column="number"]');
                const optionalCell = row.querySelector('td[data-entity-column="optional"]');
                const currencyCell = row.querySelector('td[data-entity-column="currency"]');
                const percentageCell = row.querySelector('td[data-entity-column="percentage"]');
                const badgeCell = row.querySelector('td[data-entity-column="status_badge"]');
                const iconCell = row.querySelector('td[data-entity-column="state_icon"]');
                const unknownRow = root.querySelector('[data-entity-row-key="presentation-3"]');
                const emptyRow = root.querySelector('[data-entity-row-key="presentation-4"]');
                const numberHeader = root.querySelector('th[data-entity-column="number"]');
                const referenceStyle = getComputedStyle(reference);
                const narrativeStyle = getComputedStyle(narrative);
                const lineHeight = Number.parseFloat(narrativeStyle.lineHeight);
                return {
                    reference: {
                        policy: reference.dataset.entityTextOverflow,
                        title: reference.title,
                        text: reference.textContent,
                        overflow: referenceStyle.textOverflow,
                        whiteSpace: referenceStyle.whiteSpace,
                        clips: reference.scrollWidth > reference.clientWidth,
                    },
                    narrative: {
                        policy: narrative.dataset.entityTextOverflow,
                        lines: narrative.dataset.entityLineClamp,
                        title: narrative.title,
                        text: narrative.textContent,
                        clamp: narrativeStyle.webkitLineClamp,
                        overflow: narrativeStyle.overflow,
                        boundedToTwoLines: Number.isFinite(lineHeight)
                            && narrative.getBoundingClientRect().height <= lineHeight * 2 + 2,
                    },
                    rich: {
                        custom: !!richCell.querySelector('[data-entity-presentation-rich]'),
                        overflowMarkers: richCell.querySelectorAll('[data-entity-text-overflow]').length,
                        alignment: richCell.dataset.entityAlignment,
                        tabular: richCell.dataset.entityTabularNumbers,
                        textAlign: getComputedStyle(richCell).textAlign,
                        numericVariant: getComputedStyle(richCell).fontVariantNumeric,
                    },
                    numeric: {
                        headerAlignment: numberHeader.dataset.entityAlignment,
                        headerTextAlign: getComputedStyle(numberHeader).textAlign,
                        headerForcedColors: numberHeader.className.includes('forced-colors:border'),
                        cellAlignment: numberCell.dataset.entityAlignment,
                        cellTextAlign: getComputedStyle(numberCell).textAlign,
                        cellTabular: numberCell.dataset.entityTabularNumbers,
                        numericVariant: getComputedStyle(numberCell).fontVariantNumeric,
                        signedText: numberCell.textContent.trim(),
                        optionalText: optionalCell.textContent.trim(),
                        currencyText: currencyCell.textContent.trim(),
                        percentageText: percentageCell.textContent.trim(),
                        currencyTitle: currencyCell.querySelector('[data-entity-text-overflow]').title,
                    },
                    semantic: {
                        badgeText: badgeCell.querySelector('[data-entity-semantic-cell="badge"]').textContent.trim(),
                        badgeClass: badgeCell.querySelector('.badge').className,
                        badgeForcedColors: badgeCell.querySelector('.badge').className.includes('forced-colors:border'),
                        iconName: iconCell.querySelector('[data-entity-semantic-cell="icon"]').dataset.entityIconName,
                        iconAccessible: iconCell.querySelector('.sr-only').textContent,
                        iconSvgHidden: iconCell.querySelector('svg').getAttribute('aria-hidden'),
                        iconForcedColors: iconCell.querySelector('[data-entity-semantic-cell="icon"]').className.includes('forced-colors:text'),
                        unknownBadge: unknownRow.querySelector('td[data-entity-column="status_badge"] [data-entity-semantic-fallback]').textContent.trim(),
                        unknownIcon: unknownRow.querySelector('td[data-entity-column="state_icon"] [data-entity-semantic-fallback]').textContent.trim(),
                        emptyBadge: emptyRow.querySelector('td[data-entity-column="status_badge"] [data-entity-semantic-fallback]').dataset.entitySemanticFallback,
                        emptyIcon: emptyRow.querySelector('td[data-entity-column="state_icon"] [data-entity-semantic-fallback]').dataset.entitySemanticFallback,
                    },
                    pageOverflow: document.documentElement.scrollWidth > document.documentElement.clientWidth,
                };
            })()"#,
        )
    };

    let wide_presentation = inspect_presentation().await;
    assert_eq!(wide_presentation["reference"]["policy"], json!("ellipsis"));
    assert_eq!(
        wide_presentation["reference"]["overflow"],
        json!("ellipsis")
    );
    assert_eq!(
        wide_presentation["reference"]["whiteSpace"],
        json!("nowrap")
    );
    assert_eq!(wide_presentation["reference"]["clips"], json!(true));
    assert_eq!(
        wide_presentation["reference"]["title"],
        wide_presentation["reference"]["text"]
    );
    assert_eq!(
        wide_presentation["narrative"]["policy"],
        json!("line-clamp")
    );
    assert_eq!(wide_presentation["narrative"]["lines"], json!("2"));
    assert_eq!(wide_presentation["narrative"]["clamp"], json!("2"));
    assert_eq!(wide_presentation["narrative"]["overflow"], json!("hidden"));
    assert_eq!(
        wide_presentation["narrative"]["boundedToTwoLines"],
        json!(true)
    );
    assert_eq!(
        wide_presentation["narrative"]["title"],
        wide_presentation["narrative"]["text"]
    );
    assert_eq!(wide_presentation["rich"]["custom"], json!(true));
    assert_eq!(wide_presentation["rich"]["overflowMarkers"], json!(0));
    assert_eq!(wide_presentation["rich"]["alignment"], json!("end"));
    assert_eq!(wide_presentation["rich"]["tabular"], json!("true"));
    assert_eq!(wide_presentation["rich"]["textAlign"], json!("right"));
    assert!(
        wide_presentation["rich"]["numericVariant"]
            .as_str()
            .is_some_and(|value| value.contains("tabular-nums"))
    );
    assert_eq!(
        wide_presentation["numeric"]["headerAlignment"],
        json!("end")
    );
    assert_eq!(
        wide_presentation["numeric"]["headerTextAlign"],
        json!("right")
    );
    assert_eq!(
        wide_presentation["numeric"]["headerForcedColors"],
        json!(true)
    );
    assert_eq!(wide_presentation["numeric"]["cellAlignment"], json!("end"));
    assert_eq!(
        wide_presentation["numeric"]["cellTextAlign"],
        json!("right")
    );
    assert_eq!(wide_presentation["numeric"]["cellTabular"], json!("true"));
    assert!(
        wide_presentation["numeric"]["numericVariant"]
            .as_str()
            .is_some_and(|value| value.contains("tabular-nums"))
    );
    assert_eq!(wide_presentation["numeric"]["signedText"], json!("10"));
    assert_eq!(
        wide_presentation["numeric"]["optionalText"],
        json!("Not ranked")
    );
    assert_eq!(
        wide_presentation["numeric"]["currencyText"],
        json!("-$12,345,678,901.25")
    );
    assert_eq!(
        wide_presentation["numeric"]["currencyTitle"],
        wide_presentation["numeric"]["currencyText"]
    );
    assert_eq!(
        wide_presentation["numeric"]["percentageText"],
        json!("100.00%")
    );
    assert_eq!(
        wide_presentation["semantic"]["badgeText"],
        json!("Needs review")
    );
    assert!(
        wide_presentation["semantic"]["badgeClass"]
            .as_str()
            .is_some_and(
                |classes| classes.contains("badge-soft") && classes.contains("badge-warning")
            )
    );
    assert_eq!(
        wide_presentation["semantic"]["badgeForcedColors"],
        json!(true)
    );
    assert_eq!(
        wide_presentation["semantic"]["iconName"],
        json!("circle-check")
    );
    assert_eq!(
        wide_presentation["semantic"]["iconAccessible"],
        json!("Enabled")
    );
    assert_eq!(
        wide_presentation["semantic"]["iconSvgHidden"],
        json!("true")
    );
    assert_eq!(
        wide_presentation["semantic"]["iconForcedColors"],
        json!(true)
    );
    assert_eq!(
        wide_presentation["semantic"]["unknownBadge"],
        json!("Unknown status")
    );
    assert_eq!(
        wide_presentation["semantic"]["unknownIcon"],
        json!("Unknown state")
    );
    assert_eq!(wide_presentation["semantic"]["emptyBadge"], json!("empty"));
    assert_eq!(wide_presentation["semantic"]["emptyIcon"], json!("empty"));
    assert_eq!(wide_presentation["pageOverflow"], json!(false));

    click(&harness, "[data-testid='entity-presentation-locale']").await;
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const row = document.querySelector('[data-entity-row-key="presentation-1"]');
                return {
                    badge: row.querySelector('td[data-entity-column="status_badge"] [data-entity-semantic-cell]').textContent.trim(),
                    icon: row.querySelector('td[data-entity-column="state_icon"] .sr-only').textContent,
                };
            })()"#,
        )
        .await,
        json!({ "badge": "Revisión necesaria", "icon": "Habilitado" }),
        "reactive canonical localization must update visible badge and icon accessibility copy"
    );

    let narrative_separator = "th[data-entity-column='narrative'] [role='separator']";
    let before_resize = eval_json(
        &harness,
        &format!(
            "Number(document.querySelector(\"{narrative_separator}\").getAttribute('aria-valuenow'))"
        ),
    )
    .await;
    harness
        .page()
        .find_element(narrative_separator)
        .await
        .expect("find narrative resize separator")
        .focus()
        .await
        .expect("focus narrative resize separator");
    harness
        .press_key_sequence(&[Key::ArrowLeft, Key::ArrowLeft])
        .await
        .expect("resize narrative column from the keyboard");
    let after_resize = eval_json(
        &harness,
        &format!(
            "Number(document.querySelector(\"{narrative_separator}\").getAttribute('aria-valuenow'))"
        ),
    )
    .await;
    assert!(
        after_resize.as_f64() < before_resize.as_f64(),
        "keyboard resize must reduce the narrative column width: before={before_resize}, after={after_resize}"
    );
    let resized_presentation = inspect_presentation().await;
    assert_eq!(resized_presentation["narrative"]["lines"], json!("2"));
    assert_eq!(
        resized_presentation["narrative"]["text"],
        wide_presentation["narrative"]["text"]
    );

    click(
        &harness,
        "th[data-entity-column='number'] [data-entity-sort-column='number']",
    )
    .await;
    let ascending_typed = eval_json(
        &harness,
        r#"(() => {
            const header = document.querySelector('th[data-entity-column="number"]');
            return {
                rows: Array.from(document.querySelectorAll('#entity-table-presentation-fixture tbody [data-entity-row-key]')).map(row => row.dataset.entityRowKey),
                aria: header.getAttribute('aria-sort'),
                priority: header.dataset.entitySortPriority,
                direction: header.dataset.entitySortDirection,
                marker: header.querySelector('[data-entity-sort-indicator]').textContent.trim(),
            };
        })()"#,
    )
    .await;
    assert_eq!(
        ascending_typed,
        json!({
            "rows": ["presentation-3", "presentation-2", "presentation-4", "presentation-1"],
            "aria": "ascending",
            "priority": "1",
            "direction": "ascending",
            "marker": "▲1",
        }),
        "typed numeric sort must place -3, 2, 2, 10 rather than sorting display strings"
    );
    click(
        &harness,
        "th[data-entity-column='number'] [data-entity-sort-column='number']",
    )
    .await;
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const header = document.querySelector('th[data-entity-column="number"]');
                return {
                    rows: Array.from(document.querySelectorAll('#entity-table-presentation-fixture tbody [data-entity-row-key]')).map(row => row.dataset.entityRowKey),
                    aria: header.getAttribute('aria-sort'),
                    marker: header.querySelector('[data-entity-sort-indicator]').textContent.trim(),
                };
            })()"#,
        )
        .await,
        json!({
            "rows": ["presentation-1", "presentation-2", "presentation-4", "presentation-3"],
            "aria": "descending",
            "marker": "▼1",
        }),
        "descending typed order must retain source order for the equal 2 keys"
    );

    harness
        .set_viewport(ViewportSize::new(390, 844))
        .await
        .expect("set compact EntityColumn presentation viewport");
    tokio::time::sleep(Duration::from_millis(200)).await;
    let compact_presentation = eval_json(
        &harness,
        r#"(() => {
            const row = document.querySelector('#entity-table-presentation-fixture [data-entity-row-key="presentation-1"]');
            const reference = row.querySelector('td.lg\\:hidden [data-entity-column="reference"] [data-entity-text-overflow]');
            const narrative = row.querySelector('td.lg\\:hidden [data-entity-column="narrative"] [data-entity-text-overflow]');
            const rich = row.querySelector('td.lg\\:hidden [data-entity-column="rich"]');
            const number = row.querySelector('td.lg\\:hidden [data-entity-column="number"]');
            const optional = row.querySelector('td.lg\\:hidden [data-entity-column="optional"]');
            const currency = row.querySelector('td.lg\\:hidden [data-entity-column="currency"]');
            const badge = row.querySelector('td.lg\\:hidden [data-entity-column="status_badge"]');
            const icon = row.querySelector('td.lg\\:hidden [data-entity-column="state_icon"]');
            return {
                referencePolicy: reference.dataset.entityTextOverflow,
                referenceTitle: reference.title,
                referenceText: reference.textContent,
                narrativeLines: narrative.dataset.entityLineClamp,
                narrativeTitle: narrative.title,
                narrativeText: narrative.textContent,
                richCustom: !!rich.querySelector('[data-entity-presentation-rich]'),
                richOverflowMarkers: rich.querySelectorAll('[data-entity-text-overflow]').length,
                numberAlignment: number.dataset.entityAlignment,
                numberTextAlign: getComputedStyle(number.lastElementChild).textAlign,
                numberVariant: getComputedStyle(number.lastElementChild).fontVariantNumeric,
                optionalText: optional.lastElementChild.textContent.trim(),
                currencyText: currency.lastElementChild.textContent.trim(),
                badgeText: badge.querySelector('[data-entity-semantic-cell="badge"]').textContent.trim(),
                iconAccessible: icon.querySelector('.sr-only').textContent,
                pageOverflow: document.documentElement.scrollWidth > document.documentElement.clientWidth,
            };
        })()"#,
    )
    .await;
    assert_eq!(compact_presentation["referencePolicy"], json!("ellipsis"));
    assert_eq!(
        compact_presentation["referenceTitle"],
        compact_presentation["referenceText"]
    );
    assert_eq!(compact_presentation["narrativeLines"], json!("2"));
    assert_eq!(
        compact_presentation["narrativeTitle"],
        compact_presentation["narrativeText"]
    );
    assert_eq!(compact_presentation["richCustom"], json!(true));
    assert_eq!(compact_presentation["richOverflowMarkers"], json!(0));
    assert_eq!(compact_presentation["numberAlignment"], json!("end"));
    assert_eq!(compact_presentation["numberTextAlign"], json!("right"));
    assert!(
        compact_presentation["numberVariant"]
            .as_str()
            .is_some_and(|value| value.contains("tabular-nums"))
    );
    assert_eq!(compact_presentation["optionalText"], json!("Not ranked"));
    assert_eq!(
        compact_presentation["currencyText"],
        json!("-$12,345,678,901.25")
    );
    assert_eq!(
        compact_presentation["badgeText"],
        json!("Revisión necesaria")
    );
    assert_eq!(compact_presentation["iconAccessible"], json!("Habilitado"));
    assert_eq!(compact_presentation["pageOverflow"], json!(false));

    assert_no_browser_errors(
        &harness,
        "EntityTable toolbar actions and EntityColumn overflow presentation",
    )
    .await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn client_snapshot_list_contract_works_end_to_end() {
    let harness = harness_at("/components/client-snapshot-list").await;
    begin_browser_error_capture(&harness).await;

    let initial = eval_json(
        &harness,
        r#"(() => {
            const root = document.querySelector('[data-list-page]');
            const table = root.querySelector('[data-entity-table-grid]');
            const firstHeader = table.querySelector('thead th:first-child');
            const chooser = root.querySelector('[data-entity-table] [role="menu"]');
            const datasetSelect = root.querySelector('[data-dataset-selector] select');
            const pageSizeSelect = root.querySelector('[data-entity-table] [data-entity-page-size-control] select');
            return {
                contract: root.dataset.pageContract,
                dataMode: root.querySelector('[data-entity-table]').dataset.tableDataMode,
                tableTag: table?.tagName.toLowerCase(),
                rows: table.querySelectorAll('tbody tr').length,
                initialSort: firstHeader.getAttribute('aria-sort'),
                initialSortLabel: firstHeader.querySelector('button').getAttribute('aria-label'),
                chooserText: chooser.textContent.replace(/\s+/g, ' ').trim(),
                datasetInsideFilters: !!root.querySelector('[data-filter-bar] [data-dataset-selector]'),
                selectorResettable: root.querySelector('[data-dataset-selector]').dataset.resettableFilter,
                datasetSelectId: datasetSelect.id,
                datasetSelectLabel: datasetSelect.getAttribute('aria-label'),
                pageSizeSelectId: pageSizeSelect.id,
                pageSizeSelectLabel: pageSizeSelect.getAttribute('aria-label'),
                controlIdsDistinct: datasetSelect.id !== pageSizeSelect.id,
            };
        })()"#,
    )
    .await;
    assert_eq!(initial["contract"], json!("client-snapshot-demo"));
    assert_eq!(initial["dataMode"], json!("client-snapshot"));
    assert_eq!(initial["tableTag"], json!("table"));
    assert_eq!(
        initial["rows"],
        json!(25),
        "only one page belongs in the DOM"
    );
    assert_eq!(
        initial["initialSort"],
        Value::Null,
        "inactive headers must omit aria-sort"
    );
    assert!(
        initial["initialSortLabel"]
            .as_str()
            .is_some_and(|label| label.contains("Activate to sort ascending as the only sort")),
        "system-order label: {initial}"
    );
    let chooser = initial["chooserText"].as_str().unwrap_or_default();
    assert!(chooser.contains("Status") && chooser.contains("Case type"));
    assert!(!chooser.contains("Client") && !chooser.contains("Actions"));
    assert_eq!(initial["datasetInsideFilters"], json!(false));
    assert_eq!(initial["selectorResettable"], json!("false"));
    assert_eq!(
        initial["datasetSelectId"],
        json!("client-snapshot-dataset-selector")
    );
    assert_eq!(initial["datasetSelectLabel"], json!("Office"));
    assert_eq!(
        initial["pageSizeSelectId"],
        json!("client-snapshot-page-size")
    );
    assert_eq!(initial["pageSizeSelectLabel"], json!("Rows per page"));
    assert_eq!(initial["controlIdsDistinct"], json!(true));
    assert_entity_projection_matches_wide_dom(&harness, "initial client snapshot").await;

    let sort_button = "[data-entity-table-grid] thead th:first-child button";
    harness
        .page()
        .find_element(sort_button)
        .await
        .expect("find sortable header button")
        .focus()
        .await
        .expect("focus sortable header button");
    harness
        .press_key_sequence(&[Key::Enter])
        .await
        .expect("keyboard-sort header");
    tokio::time::sleep(Duration::from_millis(100)).await;
    let ascending = eval_json(
        &harness,
        r#"(() => {
            const th = document.querySelector('[data-entity-table-grid] thead th:first-child');
            return { sort: th.getAttribute('aria-sort'), label: th.querySelector('button').getAttribute('aria-label') };
        })()"#,
    )
    .await;
    assert_eq!(ascending["sort"], json!("ascending"));
    assert!(
        ascending["label"]
            .as_str()
            .unwrap()
            .contains("Activate to sort descending as the only sort")
    );

    click(&harness, sort_button).await;
    let descending = eval_json(
        &harness,
        r#"(() => {
            const table = document.querySelector('[data-entity-table-grid]');
            const th = table.querySelector('thead th:first-child');
            return {
                sort: th.getAttribute('aria-sort'),
                label: th.querySelector('button').getAttribute('aria-label'),
                first: table.querySelector('tbody tr').dataset.rowKey,
            };
        })()"#,
    )
    .await;
    assert_eq!(descending["sort"], json!("descending"));
    assert!(
        descending["label"]
            .as_str()
            .unwrap()
            .contains("Activate to restore system order")
    );
    assert_eq!(descending["first"], json!("office-mx-071"));
    assert_entity_projection_matches_wide_dom(&harness, "descending sort").await;

    let changed = eval_json(
        &harness,
        r#"(() => {
            const search = document.querySelector('[data-filter-search] input');
            search.value = 'Client 010';
            search.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' }));
            const office = document.querySelector('[data-dataset-selector] select');
            office.value = 'office-in';
            office.dispatchEvent(new Event('change', { bubbles: true }));
            return true;
        })()"#,
    )
    .await;
    assert_eq!(changed, json!(true));
    tokio::time::sleep(Duration::from_millis(250)).await;
    let after_dataset_change = eval_json(
        &harness,
        r#"(() => ({
            search: document.querySelector('[data-filter-search] input').value,
            office: document.querySelector('[data-dataset-selector] select').value,
            sort: document.querySelector('[data-entity-table-grid] thead th:first-child').getAttribute('aria-sort'),
            row: document.querySelector('[data-entity-table-grid] tbody tr')?.dataset.rowKey,
            text: document.querySelector('[data-entity-table-grid] tbody tr')?.textContent,
        }))()"#,
    )
    .await;
    assert_eq!(after_dataset_change["search"], json!("Client 010"));
    assert_eq!(after_dataset_change["office"], json!("office-in"));
    assert_eq!(after_dataset_change["sort"], json!("descending"));
    assert_eq!(after_dataset_change["row"], json!("office-in-009"));
    assert!(
        after_dataset_change["text"]
            .as_str()
            .unwrap()
            .contains("Delhi Client 010")
    );
    assert_entity_projection_matches_wide_dom(&harness, "filtered dataset replacement").await;

    let active_filter_report = ldui_audit::audit_page(
        &harness,
        &ldui_audit::from_ui_tokens(body_font_family(&harness).await),
        &Default::default(),
    )
    .await
    .expect("audit client snapshot with an active filter chip");
    assert_eq!(
        active_filter_report.count(family::COMPONENT_DRIFT),
        0,
        "active filter controls must use design-system components:\n{}",
        active_filter_report.describe("client snapshot active filter")
    );

    click(&harness, "[data-filter-actions] button").await;
    let reset = eval_json(
        &harness,
        r#"(() => ({
            search: document.querySelector('[data-filter-search] input').value,
            office: document.querySelector('[data-dataset-selector] select').value,
            sort: document.querySelector('[data-entity-table-grid] thead th:first-child').getAttribute('aria-sort'),
            rows: document.querySelectorAll('[data-entity-table-grid] tbody tr').length,
        }))()"#,
    )
    .await;
    assert_eq!(
        reset,
        json!({ "search": "", "office": "office-in", "sort": "descending", "rows": 25 })
    );

    click(&harness, sort_button).await;
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => ({
                sort: document.querySelector('[data-entity-table-grid] thead th:first-child').getAttribute('aria-sort'),
                first: document.querySelector('[data-entity-table-grid] tbody tr').dataset.rowKey,
            }))()"#,
        )
        .await,
        json!({ "sort": null, "first": "office-in-000" })
    );

    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const select = document.querySelector('[data-entity-table] [data-entity-page-size-control] select');
                select.value = '50';
                select.dispatchEvent(new Event('change', { bubbles: true }));
                return true;
            })()"#,
        )
        .await,
        json!(true)
    );
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => ({
                rows: document.querySelectorAll('[data-entity-table-grid] tbody tr').length,
                range: document.querySelector('[data-entity-table] [data-entity-row-range]').textContent.trim(),
            }))()"#,
        )
        .await,
        json!({ "rows": 50, "range": "Showing 1-50 of 72" })
    );
    assert_entity_projection_matches_wide_dom(&harness, "page-size replacement").await;
    click(&harness, "[data-entity-page='next']").await;
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => ({
                rows: document.querySelectorAll('[data-entity-table-grid] tbody tr').length,
                first: document.querySelector('[data-entity-table-grid] tbody tr').dataset.rowKey,
            }))()"#,
        )
        .await,
        json!({ "rows": 22, "first": "office-in-050" })
    );
    assert_entity_projection_matches_wide_dom(&harness, "next page").await;
    click(&harness, "[data-entity-page='previous']").await;

    click(&harness, "[data-entity-column-chooser]").await;
    click(&harness, "[role='menu'] [data-entity-column='status']").await;
    let hidden_status = eval_json(
        &harness,
        r#"(() => ({
            statusHeader: Array.from(document.querySelectorAll('[data-entity-table-grid] thead th')).some(th => th.textContent.includes('Status')),
            stored: localStorage.getItem('ldui-entity-table:client-snapshot-demo'),
        }))()"#,
    )
    .await;
    assert_eq!(hidden_status["statusHeader"], json!(false));
    assert_entity_projection_matches_wide_dom(&harness, "hidden status column").await;
    assert_eq!(
        hidden_status["stored"],
        Value::Null,
        "controlled column changes must not use localStorage: {hidden_status}"
    );
    let state = oracle(&harness).await;
    assert!(
        state["state"]["entity_table.preferences"]["hidden_columns"]
            .as_array()
            .is_some_and(|columns| columns.contains(&json!("status"))),
        "controlled hidden-column oracle: {state}"
    );

    harness
        .page()
        .find_element(
            "[data-entity-table-grid] tbody tr:first-child td[data-entity-action='true'] button",
        )
        .await
        .expect("find row action")
        .focus()
        .await
        .expect("focus row action");
    harness
        .press_key_sequence(&[Key::Enter])
        .await
        .expect("keyboard-activate row action");
    tokio::time::sleep(Duration::from_millis(100)).await;
    let action_counts = eval_json(
        &harness,
        r#"(() => ({
            claim: document.querySelector('[data-testid="entity-claim-count"]').textContent,
            activate: document.querySelector('[data-testid="entity-activate-count"]').textContent,
        }))()"#,
    )
    .await;
    assert_eq!(action_counts, json!({ "claim": "1", "activate": "0" }));

    harness
        .page()
        .find_element("[data-entity-table-grid] tbody tr:first-child")
        .await
        .expect("find interactive row")
        .focus()
        .await
        .expect("focus interactive row");
    harness
        .press_key_sequence(&[Key::Enter])
        .await
        .expect("keyboard-activate row");
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(
        eval_json(
            &harness,
            "document.querySelector('[data-testid=\"entity-activate-count\"]').textContent",
        )
        .await,
        json!("1")
    );

    assert_eq!(
        eval_json(
            &harness,
            "window.__retainedEntityRow = document.querySelector('[data-entity-table-grid] tbody tr'); true",
        )
        .await,
        json!(true)
    );
    click(&harness, "[data-testid='toggle-revalidating']").await;
    let retained = eval_json(
        &harness,
        r#"(() => ({
            sameNode: window.__retainedEntityRow === document.querySelector('[data-entity-table-grid] tbody tr'),
            busy: document.querySelector('[data-async-data-section]').getAttribute('aria-busy'),
            alert: document.querySelector('[data-retained-state]')?.textContent.trim(),
            hidden: document.querySelector('[data-retained-content]').classList.contains('hidden'),
        }))()"#,
    )
    .await;
    assert_eq!(retained["sameNode"], json!(true));
    assert_eq!(retained["busy"], json!("true"));
    assert_eq!(retained["hidden"], json!(false));
    assert!(retained["alert"].as_str().unwrap().contains("Refreshing"));
    click(&harness, "[data-testid='toggle-revalidating']").await;

    assert_eq!(
        eval_json(
        &harness,
        r#"(() => {
            const th = document.querySelector('[data-entity-table-grid] thead th:first-child');
            const handle = th.querySelector('[role="separator"]');
            const x = handle.getBoundingClientRect().left;
            const init = { bubbles: true, pointerId: 7, pointerType: 'mouse', isPrimary: true };
            handle.dispatchEvent(new PointerEvent('pointerdown', { ...init, clientX: x, buttons: 1 }));
            handle.dispatchEvent(new PointerEvent('pointermove', { ...init, clientX: x + 90, buttons: 1 }));
            handle.dispatchEvent(new PointerEvent('pointerup', { ...init, clientX: x + 90, buttons: 0 }));
            return true;
        })()"#,
        )
        .await,
        json!(true)
    );
    // Leptos DOM updates and effects flush after the current JavaScript turn.
    // The drag and all three synthetic pointer events above intentionally
    // happen in one turn, so give both the rendered width and preference
    // persistence one scheduling beat before observing them.
    tokio::time::sleep(Duration::from_millis(50)).await;
    let resized = eval_json(
        &harness,
        r#"(() => ({
            width: document.querySelector('[data-entity-table-grid] thead th:first-child').getBoundingClientRect().width,
            stored: localStorage.getItem('ldui-entity-table:client-snapshot-demo'),
        }))()"#,
    )
    .await;
    assert!(
        resized["width"].as_f64().unwrap() > 250.0,
        "resized: {resized}"
    );
    assert_eq!(
        resized["stored"],
        Value::Null,
        "controlled widths must not use localStorage: {resized}"
    );
    let state = oracle(&harness).await;
    assert!(
        state["state"]["entity_table.preferences"]["column_widths"]["client"]
            .as_u64()
            .is_some_and(|width| width > 250),
        "controlled width oracle: {state}"
    );
    let resized_width = resized["width"].as_f64().unwrap();

    harness
        .navigate("/components/client-snapshot-list?pp-freeze=1")
        .await
        .expect("remount demo page");
    wait_for_selector(&harness, "[data-entity-table-grid] tbody tr").await;
    let restored_width = eval_json(
        &harness,
        "document.querySelector('[data-entity-table-grid] thead th:first-child').getBoundingClientRect().width",
    )
    .await
    .as_f64()
    .unwrap();
    assert!(
        restored_width + 40.0 < resized_width,
        "controlled demo must reset rather than reading browser storage: before={resized_width}, after={restored_width}"
    );
    let restored_preferences = eval_json(
        &harness,
        r#"(() => ({
            pageSize: document.querySelector('[data-entity-table] [data-entity-page-size-control] select').value,
            statusHeader: Array.from(document.querySelectorAll('[data-entity-table-grid] thead th')).some(th => th.textContent.includes('Status')),
        }))()"#,
    )
    .await;
    assert_eq!(
        restored_preferences,
        json!({ "pageSize": "25", "statusHeader": true })
    );
    let state = oracle(&harness).await;
    assert_eq!(
        state["state"]["entity_table.preferences"]["column_order"],
        json!(["client", "status", "case_type", "received", "actions"]),
        "controlled preferences reset to the consumer's mount value: {state}"
    );

    harness
        .set_viewport(ViewportSize::new(390, 844))
        .await
        .expect("set compact viewport");
    tokio::time::sleep(Duration::from_millis(300)).await;
    let compact = eval_json(
        &harness,
        r#"(() => {
            const table = document.querySelector('[data-entity-table-grid]');
            const row = table.querySelector('tbody tr');
            return {
                rows: table.querySelectorAll('tbody tr').length,
                headerDisplay: getComputedStyle(table.querySelector('thead')).display,
                compactDisplay: getComputedStyle(row.cells[0]).display,
                wideDisplay: getComputedStyle(row.cells[1]).display,
                compactText: row.cells[0].textContent.replace(/\s+/g, ' ').trim(),
                compactAction: !!row.cells[0].querySelector('button'),
            };
        })()"#,
    )
    .await;
    assert_eq!(compact["rows"], json!(25));
    assert_eq!(compact["headerDisplay"], json!("none"));
    assert_ne!(compact["compactDisplay"], json!("none"));
    assert_eq!(compact["wideDisplay"], json!("none"));
    assert!(
        compact["compactText"]
            .as_str()
            .unwrap()
            .contains("Mexico City Client 001")
    );
    assert_eq!(compact["compactAction"], json!(true));

    begin_browser_error_capture(&harness).await;
    click(
        &harness,
        "[data-entity-table-grid] tbody tr:first-child td:first-child button",
    )
    .await;
    let compact_counts = eval_json(
        &harness,
        r#"(() => ({
            claim: document.querySelector('[data-testid="entity-claim-count"]').textContent,
            activate: document.querySelector('[data-testid="entity-activate-count"]').textContent,
        }))()"#,
    )
    .await;
    assert_eq!(compact_counts, json!({ "claim": "1", "activate": "0" }));

    let base_profile = ldui_audit::from_ui_tokens(body_font_family(&harness).await);
    // The showcase deliberately gives every daisyUI `.btn` a two-layer press
    // affordance in `demo/input.css`. Declare that authored vocabulary so a
    // different shadow still fails while known buttons do not consume the
    // page's debt ceiling. daisyUI's oklab/oklch form-control shadows remain
    // ratcheted below until the audit parser can understand those colours.
    let mut declared_shadows = base_profile.shadows.clone();
    declared_shadows.extend([
        ShadowSpec::new(0.0, 6.0, 12.0, 0.15).with_spread(-2.0),
        ShadowSpec::new(0.0, 3.0, 6.0, 0.10).with_spread(-2.0),
    ]);
    let profile = base_profile.shadows(declared_shadows);
    let compact_report = ldui_audit::audit_page(&harness, &profile, &Default::default())
        .await
        .expect("audit compact client snapshot page");
    assert_not_truncated(&compact_report, "client snapshot compact");
    assert_eq!(
        compact_report.count(family::OVERLAP),
        0,
        "compact client rows overlap:\n{}",
        compact_report.describe("client snapshot compact")
    );

    harness
        .set_viewport(ViewportSize::new(1280, 800))
        .await
        .expect("restore wide viewport for visual audit");
    tokio::time::sleep(Duration::from_millis(300)).await;
    let report = ldui_audit::audit_page(&harness, &profile, &Default::default())
        .await
        .expect("audit client snapshot page");
    assert_not_truncated(&report, "/components/client-snapshot-list");
    let ceilings = [
        Ceiling::new(family::TYPOGRAPHY, 0),
        Ceiling::new(family::SHAPE, 0),
        // daisyUI's input/select shadows use oklab/oklch colours, which the
        // current engine parser cannot decode -- the same documented gap
        // commit 2fb75d3 raised /components/data-table's ceiling for.
        // Was 5 (dataset selector, search input, page-size select, status
        // filter, case filter); the hybrid column-filters wave added the
        // `client` column filter (an `input.input`) and the entity table's
        // own internal rows-per-page `select.select`, two more instances of
        // the identical stock inset box-shadow, not two new defects. Exact
        // measured debt; no slack. Lower this when that parser gap is fixed.
        Ceiling::new(family::DEPTH, 7),
        Ceiling::new(family::GRID, 0),
        Ceiling::new(family::INTERNAL, 0),
        Ceiling::new(family::COMPONENT_DRIFT, 0),
    ];
    ldui_audit::verify("/components/client-snapshot-list", &report, &ceilings)
        .unwrap_or_else(|error| panic!("{error}"));

    // Negative control: inject one violation in every newly gated style and
    // layout family, prove the engine sees it, then remove it and prove the
    // page returns to its exact baseline counts.
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const host = document.createElement('div');
                host.id = 'client-snapshot-audit-probe';
                host.innerHTML =
                    '<p style="font-size:13.37px">off-ramp type</p>' +
                    '<div style="border-radius:17px;width:40px;height:40px">off-shape</div>' +
                    '<div><div style="height:40px"></div>' +
                    '<div style="height:40px;margin-top:-20px"></div>' +
                    '<div style="height:40px;margin-top:7px"></div></div>' +
                    '<button>raw control</button>';
                document.querySelector('main').appendChild(host);
                return true;
            })()"#,
        )
        .await,
        json!(true)
    );
    let dirty = ldui_audit::audit_page(&harness, &profile, &Default::default())
        .await
        .expect("audit injected client snapshot violations");
    for visual_family in [
        family::TYPOGRAPHY,
        family::SHAPE,
        family::OVERLAP,
        family::GRID,
        family::COMPONENT_DRIFT,
    ] {
        assert!(
            dirty.count(visual_family) > report.count(visual_family),
            "negative control missed {visual_family}:\n{}",
            dirty.describe("client snapshot injected probe")
        );
    }
    assert_eq!(
        eval_json(
            &harness,
            "document.getElementById('client-snapshot-audit-probe').remove(); true",
        )
        .await,
        json!(true)
    );
    let restored = ldui_audit::audit_page(&harness, &profile, &Default::default())
        .await
        .expect("re-audit client snapshot after probe removal");
    for visual_family in [
        family::TYPOGRAPHY,
        family::SHAPE,
        family::DEPTH,
        family::OVERLAP,
        family::GRID,
        family::INTERNAL,
        family::COMPONENT_DRIFT,
    ] {
        assert_eq!(
            restored.count(visual_family),
            report.count(visual_family),
            "{visual_family} did not return to baseline after probe removal"
        );
    }

    assert_no_browser_errors(&harness, "client snapshot list journey").await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn hybrid_filters_localization_defaults_and_focus_recovery_are_framework_owned() {
    let harness = harness_at("/components/client-snapshot-list").await;
    begin_browser_error_capture(&harness).await;
    wait_for_selector(&harness, "[data-entity-column-filter-row]").await;

    let initial = eval_json(
        &harness,
        r#"(() => {
            const table = document.querySelector('[data-entity-table-grid]');
            const header = Array.from(table.querySelectorAll('thead tr:first-child th'));
            const filters = Array.from(table.querySelectorAll('[data-entity-column-filter-row] th'));
            const controls = Array.from(table.querySelectorAll('[data-entity-filter-control]'));
            header.forEach((cell, index) => cell.__hybridNode = `header-${index}`);
            return {
                headerIds: header.map(cell => cell.dataset.entityColumn),
                filterIds: filters.map(cell => cell.dataset.entityColumn),
                controls: controls.length,
                controlIds: controls.map(control => control.id),
                uniqueControlIds: new Set(controls.map(control => control.id)).size,
                labelsTargetControls: controls.every(control => control.closest('label')?.htmlFor === control.id),
                statusCell: table.querySelector('#entity-status-filter')?.closest('th')?.dataset.entityColumn,
                caseCell: table.querySelector('#entity-case-filter')?.closest('th')?.dataset.entityColumn,
                clientCell: table.querySelector('#entity-client-filter')?.closest('th')?.dataset.entityColumn,
                detachedStatus: document.querySelectorAll('[data-filter-bar] #entity-status-filter').length,
                // ldui-3br added two more standalone `FilterBar` fixtures
                // further down this same page (`filter-bar-actions-only`,
                // `filter-bar-columns-only`) for the reactivity suite's own
                // coverage; the actions-only one supplies `on_reset` and so
                // renders its own Reset button. Scope to the primary
                // FilterBar this test is about, excluding those siblings,
                // rather than counting every Reset/Save button on the page.
                resets: document.querySelectorAll('[data-filter-reset]:not([data-testid="filter-bar-actions-only"] *, [data-testid="filter-bar-columns-only"] *)').length,
                saves: document.querySelectorAll('[data-filter-save-default]:not([data-testid="filter-bar-actions-only"] *, [data-testid="filter-bar-columns-only"] *)').length,
                generation: Number(document.querySelector('[data-entity-focus-region]').dataset.entityColumnGeneration),
            };
        })()"#,
    )
    .await;
    assert_eq!(initial["headerIds"], initial["filterIds"]);
    assert_eq!(initial["controls"], json!(3));
    assert_eq!(initial["uniqueControlIds"], initial["controls"]);
    assert_eq!(initial["labelsTargetControls"], json!(true));
    assert_eq!(
        initial["controlIds"],
        json!([
            "entity-client-filter",
            "entity-status-filter",
            "entity-case-filter"
        ])
    );
    assert_eq!(initial["clientCell"], json!("client"));
    assert_eq!(initial["statusCell"], json!("status"));
    assert_eq!(initial["caseCell"], json!("case_type"));
    assert_eq!(initial["detachedStatus"], json!(0));
    assert_eq!(initial["resets"], json!(1));
    assert_eq!(initial["saves"], json!(1));
    assert_entity_projection_matches_wide_dom(&harness, "initial controlled filters").await;

    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const select = document.querySelector('#entity-status-filter');
                const sort = document.querySelector("th[data-entity-column='status']").getAttribute('aria-sort');
                select.value = 'Urgent';
                select.dispatchEvent(new Event('change', { bubbles: true }));
                return { beforeSort: sort, active: document.activeElement === select };
            })()"#,
        )
        .await["beforeSort"],
        Value::Null,
        "changing a column filter must not sort its column"
    );
    tokio::time::sleep(Duration::from_millis(100)).await;
    let filtered = eval_json(
        &harness,
        r#"(() => ({
            rows: document.querySelectorAll('[data-entity-table-grid] tbody tr').length,
            values: Array.from(document.querySelectorAll("[data-entity-table-grid] tbody td:nth-of-type(3)"))
                .filter(cell => getComputedStyle(cell).display !== 'none')
                .map(cell => cell.textContent.trim()),
            saveDisabled: document.querySelector('[data-filter-save-default]').disabled,
            resetDisabled: document.querySelector('[data-filter-reset]').disabled,
        }))()"#,
    )
    .await;
    assert_eq!(filtered["rows"], json!(24));
    assert!(
        filtered["values"]
            .as_array()
            .is_some_and(|values| values.iter().all(|value| value == "Urgent")),
        "status control did not filter the local snapshot: {filtered}"
    );
    assert_eq!(filtered["saveDisabled"], json!(false));
    assert_eq!(filtered["resetDisabled"], json!(false));
    assert_entity_projection_matches_wide_dom(&harness, "local status filter").await;

    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const select = document.querySelector('#entity-status-filter');
                select.value = 'Rejected';
                select.dispatchEvent(new Event('change', { bubbles: true }));
                return {
                    value: select.value,
                    rows: document.querySelectorAll('[data-entity-table-grid] tbody tr').length,
                };
            })()"#,
        )
        .await,
        json!({ "value": "Urgent", "rows": 24 }),
        "a rejected controlled proposal must restore the accepted DOM value"
    );

    assert_eq!(
        eval_json(
            &harness,
            "document.querySelector('[data-filter-save-default]').click(); true",
        )
        .await,
        json!(true)
    );
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => ({
                count: document.querySelector('[data-testid="entity-save-count"]').textContent,
                disabled: document.querySelector('[data-filter-save-default]').disabled,
                feedback: document.querySelector('[data-filter-save-feedback]')?.textContent.trim(),
            }))()"#,
        )
        .await,
        json!({ "count": "1", "disabled": true, "feedback": "Default view saved" })
    );
    click(&harness, "[data-filter-save-default]").await;
    assert_eq!(
        eval_json(
            &harness,
            "document.querySelector('[data-testid=\"entity-save-count\"]').textContent",
        )
        .await,
        json!("1"),
        "a disabled Save must not invoke persistence"
    );

    click(&harness, "[data-testid='save-state-dirty']").await;
    harness
        .page()
        .find_element("[data-filter-save-default]")
        .await
        .expect("find Save as Default")
        .focus()
        .await
        .expect("focus Save as Default");
    harness
        .press_key_sequence(&[Key::Enter])
        .await
        .expect("keyboard-save defaults with Enter");
    click(&harness, "[data-testid='save-state-dirty']").await;
    harness
        .page()
        .find_element("[data-filter-save-default]")
        .await
        .expect("refind Save as Default")
        .focus()
        .await
        .expect("refocus Save as Default");
    harness
        .press_key_sequence(&[Key::Space])
        .await
        .expect("keyboard-save defaults with Space");
    assert_eq!(
        eval_json(
            &harness,
            "document.querySelector('[data-testid=\"entity-save-count\"]').textContent",
        )
        .await,
        json!("3"),
        "pointer, Enter, and Space must each save exactly once"
    );

    click(&harness, "[data-testid='save-state-pending']").await;
    let pending = eval_json(
        &harness,
        r#"(() => ({
            disabled: document.querySelector('[data-filter-save-default]').disabled,
            label: document.querySelector('[data-filter-save-default]').getAttribute('aria-label'),
            status: document.querySelector('[data-filter-save-feedback="status"]')?.textContent.trim(),
        }))()"#,
    )
    .await;
    assert_eq!(pending["disabled"], json!(true));
    assert!(pending["label"].as_str().unwrap().contains("in progress"));
    assert_eq!(pending["status"], json!("Saving default view"));
    click(&harness, "[data-testid='save-state-conflict']").await;
    assert!(
        eval_json(
            &harness,
            "document.querySelector('[data-filter-save-feedback=\"alert\"]').textContent",
        )
        .await
        .as_str()
        .unwrap()
        .contains("revision changed")
    );
    click(&harness, "[data-testid='save-state-failure']").await;
    assert!(
        eval_json(
            &harness,
            "document.querySelector('[data-filter-save-feedback=\"alert\"]').textContent",
        )
        .await
        .as_str()
        .unwrap()
        .contains("network unavailable")
    );

    click(&harness, "[data-entity-column-chooser]").await;
    let active_hide = eval_json(
        &harness,
        r#"(() => {
            const item = document.querySelector("[role='menu'] [data-entity-column='status']");
            const control = item.matches('[role="menuitemcheckbox"]')
                ? item
                : item.querySelector('[role="menuitemcheckbox"]');
            const before = control.getAttribute('aria-checked');
            control.click();
            return {
                disabled: control.getAttribute('aria-disabled'),
                before,
                after: control.getAttribute('aria-checked'),
                statusHeader: !!document.querySelector("thead th[data-entity-column='status']"),
                activeCopy: item.textContent.replace(/\s+/g, ' ').trim(),
            };
        })()"#,
    )
    .await;
    assert_eq!(active_hide["disabled"], json!("true"));
    assert_eq!(active_hide["before"], json!("true"));
    assert_eq!(active_hide["after"], json!("true"));
    assert_eq!(active_hide["statusHeader"], json!(true));
    assert!(
        active_hide["activeCopy"]
            .as_str()
            .unwrap()
            .contains("Filter active")
    );
    click(
        &harness,
        "[data-entity-column-order='status'][data-entity-column-move='later']",
    )
    .await;
    click(&harness, "[role='menu'] [data-entity-column='case_type']").await;
    let aligned = eval_json(
        &harness,
        r#"(() => {
            const table = document.querySelector('[data-entity-table-grid]');
            const headerCells = Array.from(table.querySelectorAll('thead tr:first-child th'));
            headerCells.forEach(cell => cell.__beforeLocale = cell.dataset.entityColumn);
            return {
                headers: headerCells.map(cell => cell.dataset.entityColumn),
                filters: Array.from(table.querySelectorAll('[data-entity-column-filter-row] th')).map(cell => cell.dataset.entityColumn),
                statusCell: table.querySelector('#entity-status-filter')?.closest('th')?.dataset.entityColumn,
            };
        })()"#,
    )
    .await;
    assert_eq!(aligned["headers"], aligned["filters"]);
    assert_eq!(aligned["statusCell"], json!("status"));
    assert!(
        !aligned["headers"]
            .as_array()
            .unwrap()
            .contains(&json!("case_type"))
    );
    assert_entity_projection_matches_wide_dom(&harness, "reorder and hidden column").await;

    let before_locale_preferences =
        oracle(&harness).await["state"]["entity_table.preferences"].clone();
    click(&harness, "[data-testid='toggle-client-locale']").await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    let localized = eval_json(
        &harness,
        r#"(() => {
            const table = document.querySelector('[data-entity-table-grid]');
            const headers = Array.from(table.querySelectorAll('thead tr:first-child th'));
            return {
                labels: headers.map(cell => cell.textContent.replace(/\s+/g, ' ').trim()),
                sameNodes: headers.every(cell => cell.__beforeLocale === cell.dataset.entityColumn),
                statusLabel: table.querySelector('#entity-status-filter').getAttribute('aria-label'),
                statusOption: table.querySelector('#entity-status-filter option:checked').textContent,
                reset: document.querySelector('[data-filter-reset]').textContent.trim(),
                save: document.querySelector('[data-filter-save-default]').textContent.trim(),
                datasetStatus: document.querySelector('[data-dataset-selector-status]')?.textContent.trim(),
                statusValue: table.querySelector('#entity-status-filter').value,
                generation: Number(document.querySelector('[data-entity-focus-region]').dataset.entityColumnGeneration),
            };
        })()"#,
    )
    .await;
    assert!(
        localized["labels"].as_array().unwrap()[0]
            .as_str()
            .unwrap()
            .contains("Cliente")
    );
    assert_eq!(localized["sameNodes"], json!(true));
    assert_eq!(localized["statusLabel"], json!("Estado"));
    assert_eq!(localized["statusOption"], json!("Urgente"));
    assert_eq!(localized["reset"], json!("Restablecer"));
    assert_eq!(localized["save"], json!("Guardar como predeterminado"));
    assert!(
        localized["datasetStatus"]
            .as_str()
            .unwrap()
            .starts_with("Mostrando ")
    );
    assert_eq!(localized["statusValue"], json!("Urgent"));
    assert!(localized["generation"].as_u64() > initial["generation"].as_u64());
    assert_eq!(
        oracle(&harness).await["state"]["entity_table.preferences"],
        before_locale_preferences,
        "locale-only column replacement reset surviving table preferences"
    );
    assert_entity_projection_matches_wide_dom(&harness, "localized column replacement").await;
    let localized_wide_projection =
        oracle(&harness).await["state"]["entity_table.display_projection"].clone();

    harness
        .set_viewport(ViewportSize::new(390, 844))
        .await
        .expect("set localized compact viewport");
    tokio::time::sleep(Duration::from_millis(150)).await;
    let compact = eval_json(
        &harness,
        r#"(() => ({
            rowCopy: document.querySelector('[data-entity-table-grid] tbody tr td:first-child').textContent.replace(/\s+/g, ' ').trim(),
            panel: document.querySelector('[data-entity-responsive-filter-panel]')?.textContent.replace(/\s+/g, ' ').trim(),
            panelControls: document.querySelectorAll('[data-entity-responsive-filter-panel] [data-entity-filter-control]').length,
            headerControls: document.querySelectorAll('[data-entity-column-filter-row] [data-entity-filter-control]').length,
            controlIds: Array.from(document.querySelectorAll('[data-entity-filter-control]')).map(control => control.id),
            uniqueControlIds: new Set(Array.from(document.querySelectorAll('[data-entity-filter-control]')).map(control => control.id)).size,
            statusId: document.querySelector('[data-entity-filter-control="status"]')?.id,
            caseId: document.querySelector('[data-entity-filter-control="case_type"]')?.id,
            statusValue: document.querySelector('[data-entity-filter-control="status"]')?.value,
            clearStatus: document.querySelectorAll('[data-entity-clear-filter="status"]').length,
            caseHidden: !Array.from(document.querySelectorAll('[data-entity-table-grid] tbody tr:first-child td[data-entity-column="case_type"]'))
                .some(cell => getComputedStyle(cell).display !== 'none'),
        }))()"#,
    )
    .await;
    assert!(
        compact["rowCopy"].as_str().unwrap().contains("Cliente")
            && compact["rowCopy"].as_str().unwrap().contains("Estado"),
        "default compact copy retained the old locale: {compact}"
    );
    assert!(
        compact["panel"]
            .as_str()
            .unwrap()
            .contains("Filtros de columnas")
    );
    assert!(compact["panel"].as_str().unwrap().contains("Estado"));
    assert!(compact["panel"].as_str().unwrap().contains("Tipo de caso"));
    assert_eq!(compact["panelControls"], json!(3));
    assert_eq!(compact["headerControls"], json!(0));
    assert_eq!(compact["uniqueControlIds"], compact["panelControls"]);
    assert_eq!(
        compact["statusId"],
        json!("entity-status-filter-responsive")
    );
    assert_eq!(compact["caseId"], json!("entity-case-filter-responsive"));
    assert_eq!(compact["statusValue"], json!("Urgent"));
    assert_eq!(compact["clearStatus"], json!(1));
    assert_eq!(compact["caseHidden"], json!(true));
    assert_eq!(
        oracle(&harness).await["state"]["entity_table.display_projection"],
        localized_wide_projection,
        "compact layout changed the atomic display projection"
    );

    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const select = document.querySelector('[data-entity-filter-control="case_type"]');
                select.value = 'Family';
                select.dispatchEvent(new Event('change', { bubbles: true }));
                return true;
            })()"#,
        )
        .await,
        json!(true)
    );
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(
        eval_json(
            &harness,
            "document.querySelector('[data-entity-filter-control=\"case_type\"]').value",
        )
        .await,
        json!("Family")
    );
    harness
        .page()
        .find_element("[data-entity-clear-filter='status']")
        .await
        .expect("find compact status clear control")
        .focus()
        .await
        .expect("focus compact status clear control");
    harness
        .press_key_sequence(&[Key::Enter])
        .await
        .expect("clear the controlled status filter with Enter");
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => ({
                value: document.querySelector('[data-entity-filter-control="status"]').value,
                clearButtons: document.querySelectorAll('[data-entity-clear-filter="status"]').length,
                caseValue: document.querySelector('[data-entity-filter-control="case_type"]').value,
                uniqueIds: new Set(Array.from(document.querySelectorAll('[data-entity-filter-control]')).map(control => control.id)).size,
                controlCount: document.querySelectorAll('[data-entity-filter-control]').length,
            }))()"#,
        )
        .await,
        json!({ "value": "", "clearButtons": 0, "caseValue": "Family", "uniqueIds": 3, "controlCount": 3 })
    );
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const select = document.querySelector('[data-entity-filter-control="status"]');
                select.value = 'Urgent';
                select.dispatchEvent(new Event('change', { bubbles: true }));
                return true;
            })()"#,
        )
        .await,
        json!(true)
    );
    tokio::time::sleep(Duration::from_millis(100)).await;
    harness
        .set_viewport(ViewportSize::new(1280, 800))
        .await
        .expect("restore wide viewport");
    tokio::time::sleep(Duration::from_millis(150)).await;

    // Restoring: re-checking `case_type`'s chooser item unhides it even
    // though its filter is still active ("Family", set while it was hidden
    // via the responsive fallback panel above). `EntityColumnFilter`'s
    // `disabled` guard is one-directional -- it blocks HIDING a visible,
    // actively-filtered column (see the `status` column's `active_hide`
    // assertions earlier in this test), never SHOWING an already-hidden
    // one; otherwise a column filtered while hidden could never be restored
    // without first clearing its filter.
    click(&harness, "[data-entity-column-chooser]").await;
    click(&harness, "[role='menu'] [data-entity-column='case_type']").await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    let restored_filter = eval_json(
        &harness,
        r#"(() => ({
            total: document.querySelectorAll('[data-entity-filter-control="case_type"]').length,
            aligned: document.querySelector('[data-entity-filter-control="case_type"]')?.closest('th')?.dataset.entityColumn,
            value: document.querySelector('[data-entity-filter-control="case_type"]')?.value,
            fallbackPanel: document.querySelectorAll('[data-entity-responsive-filter-panel]').length,
        }))()"#,
    )
    .await;
    assert_eq!(restored_filter["total"], json!(1));
    assert_eq!(restored_filter["aligned"], json!("case_type"));
    assert_eq!(restored_filter["value"], json!("Family"));
    assert_eq!(restored_filter["fallbackPanel"], json!(0));
    assert_entity_projection_matches_wide_dom(&harness, "restored hidden filtered column").await;

    click(&harness, "[data-filter-reset]").await;
    click(&harness, "[data-testid='toggle-client-locale']").await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const rows = Array.from(document.querySelectorAll('[data-entity-row-key]'));
                rows.forEach(row => row.__stableEntityRow = row.dataset.entityRowKey);
                return rows.length;
            })()"#,
        )
        .await,
        json!(25)
    );
    click(
        &harness,
        "[data-entity-table-grid] thead tr:first-child th[data-entity-column='status']",
    )
    .await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    let stable_rows = eval_json(
        &harness,
        r#"(() => {
            const retained = Array.from(document.querySelectorAll('[data-entity-row-key]'))
                .filter(row => row.__stableEntityRow !== undefined);
            return {
                retained: retained.length,
                sameNodes: retained.every(row => row.__stableEntityRow === row.dataset.entityRowKey),
            };
        })()"#,
    )
    .await;
    assert!(stable_rows["retained"].as_u64().unwrap() > 0);
    assert_eq!(
        stable_rows["sameNodes"],
        json!(true),
        "sorting replaced keyed row nodes instead of moving them"
    );

    let focus_before = eval_json(
        &harness,
        r#"(() => {
            const buttons = Array.from(document.querySelectorAll('[data-entity-row-action="claim"] button'))
                .filter(button => button.getBoundingClientRect().width > 0);
            const first = buttons[0];
            const row = first.closest('[data-entity-row-key]');
            const next = buttons[1].closest('[data-entity-row-key]');
            first.focus();
            return { current: row.dataset.entityRowKey, expected: next.dataset.entityRowKey };
        })()"#,
    )
    .await;
    harness
        .press_key_sequence(&[Key::Enter])
        .await
        .expect("claim and remove focused row");
    tokio::time::sleep(Duration::from_millis(150)).await;
    let recovered = eval_json(
        &harness,
        r#"(() => ({
            row: document.activeElement?.closest('[data-entity-row-key]')?.dataset.entityRowKey ?? null,
            action: document.activeElement?.closest('[data-entity-row-action]')?.dataset.entityRowAction ?? null,
            removedStillPresent: !!document.querySelector(`[data-entity-row-key="${window.__removedKey || ''}"]`),
        }))()"#,
    )
    .await;
    assert_eq!(recovered["row"], focus_before["expected"]);
    assert_eq!(recovered["action"], json!("claim"));

    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const button = Array.from(document.querySelectorAll('[data-entity-row-action="claim"] button'))
                    .find(button => button.getBoundingClientRect().width > 0);
                const row = button.closest('[data-entity-row-key]');
                const status = row.querySelector('td:nth-of-type(3)')?.textContent.trim();
                button.focus();
                const select = document.querySelector('[data-entity-filter-control="status"]');
                select.value = status === 'Urgent' ? 'Ready' : 'Urgent';
                select.dispatchEvent(new Event('change', { bubbles: true }));
                return true;
            })()"#,
        )
        .await,
        json!(true)
    );
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(
        eval_json(
            &harness,
            "document.activeElement?.matches('[data-entity-focus-region]') ?? false",
        )
        .await,
        json!(true),
        "filtering a still-present source row out must fall back to the table region"
    );

    click(&harness, "[data-filter-reset]").await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    let retained_action = eval_json(
        &harness,
        r#"(() => {
            const button = Array.from(document.querySelectorAll('[data-retain-row]'))
                .find(button => button.getBoundingClientRect().width > 0);
            const key = button.closest('[data-entity-row-key]').dataset.entityRowKey;
            button.focus();
            button.click();
            return {
                key,
                focused: document.activeElement === button,
                present: !!document.querySelector(`[data-entity-row-key="${key}"]`),
            };
        })()"#,
    )
    .await;
    assert_eq!(retained_action["focused"], json!(true));
    assert_eq!(retained_action["present"], json!(true));
    assert_eq!(
        eval_json(
            &harness,
            "document.querySelector('[data-testid=\"entity-retain-count\"]').textContent",
        )
        .await,
        json!("1"),
        "a non-removing row action must fire once and retain native focus"
    );

    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const claim = Array.from(document.querySelectorAll('[data-claim-row]'))
                    .find(button => button.getBoundingClientRect().width > 0);
                const search = document.querySelector('[data-filter-bar] input[type="search"]');
                claim.focus();
                search.focus();
                claim.click();
                return document.activeElement === search;
            })()"#,
        )
        .await,
        json!(true)
    );
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(
        eval_json(
            &harness,
            "document.activeElement === document.querySelector('[data-filter-bar] input[type=\"search\"]')",
        )
        .await,
        json!(true),
        "row removal stole focus after the user had moved to search"
    );

    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const claim = Array.from(document.querySelectorAll('[data-claim-row]'))
                    .find(button => button.getBoundingClientRect().width > 0);
                claim.focus();
                document.querySelector('[data-testid="change-access-generation"]').click();
                return document.activeElement === claim;
            })()"#,
        )
        .await,
        json!(true)
    );
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const focused = document.activeElement;
                focused.click();
                return true;
            })()"#,
        )
        .await,
        json!(true)
    );
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(
        eval_json(
            &harness,
            "({ action: document.activeElement?.closest('[data-entity-row-action]')?.dataset.entityRowAction ?? null })",
        )
        .await["action"],
        Value::Null,
        "an access-generation change allowed later recovery into another row"
    );

    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const action = Array.from(document.querySelectorAll('[data-retain-row]'))
                    .find(button => button.getBoundingClientRect().width > 0);
                const selector = document.querySelector('[data-dataset-selector] select');
                action.focus();
                selector.value = 'office-in';
                selector.dispatchEvent(new Event('change', { bubbles: true }));
                return true;
            })()"#,
        )
        .await,
        json!(true)
    );
    tokio::time::sleep(Duration::from_millis(150)).await;
    let cross_dataset_focus = eval_json(
        &harness,
        r#"(() => ({
            action: document.activeElement?.closest('[data-entity-row-action]')?.dataset.entityRowAction ?? null,
            allNewDataset: Array.from(document.querySelectorAll('[data-entity-row-key]'))
                .every(row => row.dataset.entityRowKey.startsWith('office-in-')),
        }))()"#,
    )
    .await;
    assert_eq!(cross_dataset_focus["action"], Value::Null);
    assert_eq!(cross_dataset_focus["allNewDataset"], json!(true));

    common::axe::assert_axe_clean(
        &harness,
        None,
        "hybrid filters, localization, defaults, and focus recovery",
    )
    .await;
    assert_no_browser_errors(&harness, "hybrid EntityTable foundation").await;
}

/// Controlled single-row selection (ldui-sh3): a caller-owned `selected_key`
/// drives both `aria-selected`/styling and a separate master-detail readout,
/// proposal-first (a rejected proposal never paints), coherent across the
/// wide and compact presentations (they are one shared `<tr>`), keyboard
/// Space works identically to a click, a row-action control neither selects
/// nor activates, and removing the accepted key's row leaves the table with
/// no selected row instead of aliasing a different one.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn entity_table_selection_drives_master_detail_and_survives_removal() {
    let harness = harness_at("/components/entity-table-selection").await;
    begin_browser_error_capture(&harness).await;
    wait_for_selector(
        &harness,
        "#entity-selection-table tbody tr[data-entity-row-key]",
    )
    .await;

    // Nothing selected yet: no row carries `aria-selected="true"`, and the
    // master-detail panel -- driven purely by the same accepted key -- shows
    // no row.
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => ({
                selected: Array.from(document.querySelectorAll('#entity-selection-table tbody tr[aria-selected="true"]')).map(row => row.dataset.entityRowKey),
                detail: document.querySelector('[data-testid="entity-selection-detail"]').textContent.trim(),
            }))()"#,
        )
        .await,
        json!({ "selected": [], "detail": "(no row selected)" })
    );

    // A plain click on a row-action control must neither select nor
    // activate the row it sits in (`event_origin_is_action` / the action
    // cell's own stop-propagation). Wide and compact share one `<tr>`, so
    // this `data-testid` exists twice at this viewport -- once in the
    // (visible) wide `<td>`, once in the compact `<td class="lg:hidden">`
    // that precedes it in document order. Scope to the wide `<td>`,
    // matching how the rest of this test scopes to
    // `td[data-entity-column='client']`, so the click lands on the visible
    // node rather than chromiumoxide's document-order-first (hidden) match.
    click(
        &harness,
        "#entity-selection-table tbody tr[data-entity-row-key='office-mx-1'] td[data-entity-column='view'] [data-testid='entity-selection-row-action']",
    )
    .await;
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => ({
                actionClicks: Number(document.querySelector('[data-testid="entity-selection-action-clicks"]').textContent),
                activations: Number(document.querySelector('[data-testid="entity-selection-activations"]').textContent),
                proposals: Number(document.querySelector('[data-testid="entity-selection-proposals"]').textContent),
                selected: Array.from(document.querySelectorAll('#entity-selection-table tbody tr[aria-selected="true"]')).map(row => row.dataset.entityRowKey),
            }))()"#,
        )
        .await,
        json!({ "actionClicks": 1, "activations": 0, "proposals": 0, "selected": [] }),
        "a row-action click must not select or activate the row"
    );

    // A plain click elsewhere on the row proposes and (proposals accepted by
    // default) becomes the accepted selection: one proposal, one activation
    // (they coexist), `aria-selected` + the selected class land on the row's
    // single shared `<tr>`, and the master-detail panel reflects the same
    // accepted key.
    click(
        &harness,
        "#entity-selection-table tbody tr[data-entity-row-key='office-mx-1'] td[data-entity-column='client']",
    )
    .await;
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const row = document.querySelector('#entity-selection-table tbody tr[data-entity-row-key="office-mx-1"]');
                return {
                    acceptedKey: document.querySelector('[data-testid="entity-selection-selected-key"]').textContent.trim(),
                    proposals: Number(document.querySelector('[data-testid="entity-selection-proposals"]').textContent),
                    activations: Number(document.querySelector('[data-testid="entity-selection-activations"]').textContent),
                    selected: Array.from(document.querySelectorAll('#entity-selection-table tbody tr[aria-selected="true"]')).map(row => row.dataset.entityRowKey),
                    selectedClass: row.classList.contains('bg-base-200'),
                    detail: document.querySelector('[data-testid="entity-selection-detail"]').textContent.trim(),
                };
            })()"#,
        )
        .await,
        json!({
            "acceptedKey": "office-mx-1",
            "proposals": 1,
            "activations": 1,
            "selected": ["office-mx-1"],
            "selectedClass": true,
            "detail": "Mexico City Client 1 — Urgent",
        })
    );

    // Coherent across wide and compact presentations: they are one shared
    // `<tr>`, so shrinking below the `lg:` breakpoint swaps which `<td>` is
    // visible but must not disturb the row's `aria-selected`/selected class.
    harness
        .set_viewport(ViewportSize::TABLET)
        .await
        .expect("shrink to a compact-layout viewport");
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const row = document.querySelector('#entity-selection-table tbody tr[data-entity-row-key="office-mx-1"]');
                const wideCell = row.querySelector('td[data-entity-column="client"]');
                const compactCell = row.querySelector('td.lg\\:hidden');
                return {
                    ariaSelected: row.getAttribute('aria-selected'),
                    selectedClass: row.classList.contains('bg-base-200'),
                    wideHidden: getComputedStyle(wideCell).display === 'none',
                    compactVisible: getComputedStyle(compactCell).display !== 'none',
                };
            })()"#,
        )
        .await,
        json!({
            "ariaSelected": "true",
            "selectedClass": true,
            "wideHidden": true,
            "compactVisible": true,
        }),
        "selected styling/aria-selected must hold on the same <tr> in the compact layout"
    );
    harness
        .set_viewport(ViewportSize::SMALL)
        .await
        .expect("restore the wide-layout viewport");

    // A rejected proposal never paints: the accepted key, aria-selected row,
    // and detail panel all stay on office-mx-1 even though a new key was
    // proposed.
    click(&harness, "[data-testid='entity-selection-accept']").await;
    click(
        &harness,
        "#entity-selection-table tbody tr[data-entity-row-key='office-mx-2'] td[data-entity-column='client']",
    )
    .await;
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => ({
                acceptedKey: document.querySelector('[data-testid="entity-selection-selected-key"]').textContent.trim(),
                lastProposal: document.querySelector('[data-testid="entity-selection-last-proposal"]').textContent.trim(),
                proposals: Number(document.querySelector('[data-testid="entity-selection-proposals"]').textContent),
                selected: Array.from(document.querySelectorAll('#entity-selection-table tbody tr[aria-selected="true"]')).map(row => row.dataset.entityRowKey),
                detail: document.querySelector('[data-testid="entity-selection-detail"]').textContent.trim(),
            }))()"#,
        )
        .await,
        json!({
            "acceptedKey": "office-mx-1",
            "lastProposal": "office-mx-2",
            "proposals": 2,
            "selected": ["office-mx-1"],
            "detail": "Mexico City Client 1 — Urgent",
        }),
        "a declined selection proposal must not paint or replace the accepted row"
    );

    // Re-enable acceptance; keyboard Space on a focused row proposes and
    // selects exactly like a click. Focus and selection stay distinct --
    // focusing the row alone (without Space/Enter/click) must not select it.
    click(&harness, "[data-testid='entity-selection-accept']").await;
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                document.querySelector('#entity-selection-table tbody tr[data-entity-row-key="office-mx-3"]').focus();
                return {
                    focused: document.activeElement.dataset.entityRowKey,
                    selected: Array.from(document.querySelectorAll('#entity-selection-table tbody tr[aria-selected="true"]')).map(row => row.dataset.entityRowKey),
                };
            })()"#,
        )
        .await,
        json!({ "focused": "office-mx-3", "selected": ["office-mx-1"] }),
        "focusing a row must not itself select it"
    );
    harness
        .press_key_sequence(&[Key::Space])
        .await
        .expect("Space selects the focused entity row");
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => ({
                acceptedKey: document.querySelector('[data-testid="entity-selection-selected-key"]').textContent.trim(),
                proposals: Number(document.querySelector('[data-testid="entity-selection-proposals"]').textContent),
                selected: Array.from(document.querySelectorAll('#entity-selection-table tbody tr[aria-selected="true"]')).map(row => row.dataset.entityRowKey),
                detail: document.querySelector('[data-testid="entity-selection-detail"]').textContent.trim(),
            }))()"#,
        )
        .await,
        json!({
            "acceptedKey": "office-mx-3",
            "proposals": 3,
            "selected": ["office-mx-3"],
            "detail": "Mexico City Client 3 — Ready",
        }),
        "keyboard Space must select the focused row exactly like a click"
    );

    // Removing the accepted key's row (e.g. it left a live pool) is a
    // fail-safe: the table renders the remaining rows without error, no row
    // renders selected (there is no positional fallback to alias a
    // different entity), and the master-detail panel -- which looks the
    // accepted key up in the same data -- reflects that too, entirely by
    // construction rather than special-cased removal handling.
    click(&harness, "[data-testid='entity-selection-remove-selected']").await;
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => ({
                acceptedKey: document.querySelector('[data-testid="entity-selection-selected-key"]').textContent.trim(),
                remainingKeys: Array.from(document.querySelectorAll('#entity-selection-table tbody tr[data-entity-row-key]')).map(row => row.dataset.entityRowKey).sort(),
                selected: Array.from(document.querySelectorAll('#entity-selection-table tbody tr[aria-selected="true"]')).map(row => row.dataset.entityRowKey),
                detail: document.querySelector('[data-testid="entity-selection-detail"]').textContent.trim(),
            }))()"#,
        )
        .await,
        json!({
            "acceptedKey": "office-mx-3",
            "remainingKeys": ["office-mx-1", "office-mx-2"],
            "selected": [],
            "detail": "(no row selected)",
        }),
        "removing the selected row's data must leave no row selected, without crashing"
    );

    common::axe::assert_axe_clean(&harness, None, "entity table controlled selection").await;
    assert_no_browser_errors(&harness, "entity table controlled selection").await;
}

/// Reads the framework-owned primary/secondary presentation of the
/// `contact` column, for one row, at whichever width (wide `td` or the
/// compact `td.lg:hidden` row) is currently laid out.
async fn inspect_contact_presentation(
    harness: &pixelproof_web::Harness,
    row_key: &str,
    compact: bool,
) -> Value {
    let selector = if compact {
        // `td.lg\:hidden` needs the class-name colon CSS-escaped, but this
        // string is spliced into a double-quoted JS string literal by
        // `eval_json` below: a single backslash there is an unrecognized JS
        // string escape, so JS drops it and the browser never sees the
        // escape at all (`SyntaxError: ... is not a valid selector`).
        // `[class~='lg:hidden']` matches the same single class token without
        // any CSS escaping, so it survives the JS string round-trip intact.
        // (Single-quoted, not double: the whole selector is itself spliced
        // into a double-quoted JS string literal below.)
        format!(
            "#entity-table-presentation-fixture [data-entity-row-key='{row_key}'] td[class~='lg:hidden'] [data-entity-column='contact']"
        )
    } else {
        format!(
            "#entity-table-presentation-fixture [data-entity-row-key='{row_key}'] td[data-entity-column='contact']"
        )
    };
    eval_json(
        harness,
        &format!(
            r#"(() => {{
                const cell = document.querySelector("{selector}");
                const wrapper = cell.querySelector('[data-entity-semantic-cell="primary-secondary"]');
                const decorative = wrapper.querySelector(':scope > [aria-hidden="true"]');
                const primaryLine = wrapper.querySelector('[data-entity-primary-secondary-line="primary"]');
                const secondaryLine = wrapper.querySelector('[data-entity-primary-secondary-line="secondary"]');
                const srOnly = wrapper.querySelector(':scope > .sr-only');
                return {{
                    decorativeAriaHidden: decorative?.getAttribute('aria-hidden') ?? null,
                    decorativeContainsSrOnly: decorative ? decorative.contains(srOnly) : null,
                    primaryText: primaryLine?.textContent ?? null,
                    primaryForcedColors: primaryLine?.className.includes('forced-colors:text') ?? false,
                    primaryOverflow: primaryLine?.dataset.entityTextOverflow ?? null,
                    hasSecondary: !!secondaryLine,
                    secondaryText: secondaryLine?.textContent ?? null,
                    secondaryForcedColors: secondaryLine?.className.includes('forced-colors:text') ?? false,
                    accessibleText: srOnly?.textContent ?? null,
                    wrapperTitle: wrapper.getAttribute('title'),
                }};
            }})()"#
        ),
    )
    .await
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn entity_column_primary_secondary_composes_two_accessible_lines() {
    let harness = harness_at("/components/entity-table-presentation").await;
    wait_for_selector(
        &harness,
        "#entity-table-presentation-fixture [data-entity-row-key='presentation-1']",
    )
    .await;
    begin_browser_error_capture(&harness).await;

    // A row with a non-empty secondary line: two visible lines, decorative
    // and hidden from assistive technology, plus exactly one accessible
    // name -- the canonical, complete text -- carried by the sole `sr-only`
    // node, so nothing is ever announced twice.
    let with_secondary = inspect_contact_presentation(&harness, "presentation-1", false).await;
    assert_eq!(with_secondary["decorativeAriaHidden"], json!("true"));
    assert_eq!(with_secondary["decorativeContainsSrOnly"], json!(false));
    assert_eq!(with_secondary["primaryText"], json!("Jordan Blake"));
    assert_eq!(with_secondary["primaryForcedColors"], json!(true));
    assert_eq!(with_secondary["primaryOverflow"], json!("wrap"));
    assert_eq!(with_secondary["hasSecondary"], json!(true));
    assert_eq!(with_secondary["secondaryText"], json!("Role: Team lead"));
    assert_eq!(with_secondary["secondaryForcedColors"], json!(true));
    assert_eq!(
        with_secondary["accessibleText"],
        json!("Jordan Blake (Role: Team lead)"),
        "the sr-only accessible name must be the complete canonical value"
    );
    assert_eq!(with_secondary["wrapperTitle"], Value::Null);

    // An empty-but-present secondary value normalizes away: no secondary
    // line, no extra spacing, no leftover punctuation, and the accessible
    // name collapses to just the name.
    let empty_secondary = inspect_contact_presentation(&harness, "presentation-2", false).await;
    assert_eq!(empty_secondary["primaryText"], json!("Sam Rivera"));
    assert_eq!(empty_secondary["hasSecondary"], json!(false));
    assert_eq!(empty_secondary["secondaryText"], Value::Null);
    assert_eq!(empty_secondary["accessibleText"], json!("Sam Rivera"));

    // An absent (`None`) secondary value behaves identically to an empty one.
    let absent_secondary = inspect_contact_presentation(&harness, "presentation-3", false).await;
    assert_eq!(absent_secondary["primaryText"], json!("Alex Chen"));
    assert_eq!(absent_secondary["hasSecondary"], json!(false));
    assert_eq!(absent_secondary["accessibleText"], json!("Alex Chen"));

    // Reactive ROW-DATA replacement is a different reactive primitive from a
    // columns-Signal swap: the fixture's `columns` Signal only tracks
    // `column_locale`, never the row-data toggle, so it must leave the
    // contact column's rendered lines untouched -- proving the two
    // mechanisms are isolated before the columns-Signal assertion below.
    click(&harness, "[data-testid='entity-presentation-locale']").await;
    let after_row_toggle = inspect_contact_presentation(&harness, "presentation-1", false).await;
    assert_eq!(
        after_row_toggle["secondaryText"], with_secondary["secondaryText"],
        "a row-data-only toggle must not touch the columns-Signal-driven presentation"
    );
    assert_eq!(
        after_row_toggle["accessibleText"],
        with_secondary["accessibleText"]
    );

    // Reactive COLUMN replacement (the established meaning in this codebase:
    // swapping the whole `columns` prop for a new `Signal<Vec<EntityColumn<T>>>`
    // value, see `ColumnStore::Reactive` in component.rs and the
    // "locale-only column replacement reset surviving table preferences"
    // case in `controlled_preferences_reorder_columns_and_compose_sort_clauses`
    // above). The new Vec's `contact` column carries fresh primary/secondary
    // closures -- a locale-style relabel of the secondary composition -- so
    // this proves EntityColumn::primary_secondary re-renders both lines when
    // the *columns list itself* is replaced, not just row data, and that the
    // framework's column-generation marker advances accordingly.
    let generation_before = eval_json(
        &harness,
        "Number(document.querySelector('[data-entity-focus-region]').dataset.entityColumnGeneration)",
    )
    .await;
    click(
        &harness,
        "[data-testid='entity-presentation-column-locale']",
    )
    .await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    let generation_after = eval_json(
        &harness,
        "Number(document.querySelector('[data-entity-focus-region]').dataset.entityColumnGeneration)",
    )
    .await;
    assert!(
        generation_after.as_f64() > generation_before.as_f64(),
        "swapping the columns Signal must bump the column-generation marker: before={generation_before}, after={generation_after}"
    );
    let header_text = eval_json(
        &harness,
        "document.querySelector(\"#entity-table-presentation-fixture th[data-entity-column='contact']\").textContent.replace(/\\s+/g, ' ').trim()",
    )
    .await;
    assert!(
        header_text
            .as_str()
            .is_some_and(|text| text.contains("Principal y secundario")),
        "the columns Signal swap must relabel the contact header: {header_text}"
    );
    let column_localized = inspect_contact_presentation(&harness, "presentation-1", false).await;
    assert_eq!(
        column_localized["primaryText"],
        json!("Jordan Blake"),
        "the primary line's closure is unchanged by the relabel, only the secondary's is"
    );
    assert_eq!(column_localized["secondaryText"], json!("Rol: Team lead"));
    assert_eq!(
        column_localized["accessibleText"],
        json!("Jordan Blake (Rol: Team lead)"),
        "the columns Signal swap must update the accessible line alongside the visual ones"
    );
    let column_localized_empty =
        inspect_contact_presentation(&harness, "presentation-3", false).await;
    assert_eq!(
        column_localized_empty["hasSecondary"],
        json!(false),
        "a row with no role stays secondary-less after the columns Signal swap"
    );
    assert_eq!(column_localized_empty["accessibleText"], json!("Alex Chen"));

    // Resizing the column changes only geometry: both lines keep their text.
    let contact_separator = "th[data-entity-column='contact'] [role='separator']";
    harness
        .page()
        .find_element(contact_separator)
        .await
        .expect("find contact resize separator")
        .focus()
        .await
        .expect("focus contact resize separator");
    let before_resize = eval_json(
        &harness,
        &format!(
            "Number(document.querySelector(\"{contact_separator}\").getAttribute('aria-valuenow'))"
        ),
    )
    .await;
    harness
        .press_key_sequence(&[Key::ArrowLeft, Key::ArrowLeft])
        .await
        .expect("resize the contact column from the keyboard");
    let after_resize = eval_json(
        &harness,
        &format!(
            "Number(document.querySelector(\"{contact_separator}\").getAttribute('aria-valuenow'))"
        ),
    )
    .await;
    assert!(
        after_resize.as_f64() < before_resize.as_f64(),
        "keyboard resize must reduce the contact column width: before={before_resize}, after={after_resize}"
    );
    let resized = inspect_contact_presentation(&harness, "presentation-1", false).await;
    assert_eq!(resized["primaryText"], column_localized["primaryText"]);
    assert_eq!(resized["secondaryText"], column_localized["secondaryText"]);

    // Compact width: the same primary/secondary structure renders inside
    // the compact (label/value) row instead of the wide `<td>`.
    harness
        .set_viewport(ViewportSize::new(390, 844))
        .await
        .expect("set compact viewport for the contact column");
    tokio::time::sleep(Duration::from_millis(150)).await;
    let compact = inspect_contact_presentation(&harness, "presentation-1", true).await;
    assert_eq!(compact["primaryText"], json!("Jordan Blake"));
    assert_eq!(compact["secondaryText"], json!("Rol: Team lead"));
    assert_eq!(
        compact["accessibleText"],
        json!("Jordan Blake (Rol: Team lead)")
    );
    let compact_empty = inspect_contact_presentation(&harness, "presentation-3", true).await;
    assert_eq!(compact_empty["hasSecondary"], json!(false));
    assert_eq!(
        eval_json(
            &harness,
            "document.documentElement.scrollWidth > document.documentElement.clientWidth"
        )
        .await,
        json!(false),
        "the compact contact cell must not overflow the page"
    );
    harness
        .set_viewport(ViewportSize::new(1280, 800))
        .await
        .expect("restore wide viewport before hiding the contact column");
    // Settle after the viewport change before the next CDP click, matching
    // the established pattern elsewhere in this file (see the identical
    // restore-then-click sequence above): without it the click's box model
    // can be computed against the pre-reflow (compact) layout and land on
    // the wrong coordinates, so the column chooser never opens and the
    // subsequent menu-item click is a no-op.
    tokio::time::sleep(Duration::from_millis(150)).await;

    // Hiding: the column chooser removing `contact` drops both the header
    // and every row's presentation from the wide DOM.
    click(&harness, "[data-entity-column-chooser]").await;
    click(&harness, "[role='menu'] [data-entity-column='contact']").await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    // Nested in an object rather than asserted as the eval's own bare
    // top-level result: chromiumoxide's `EvaluationResult::into_value`
    // deserializes `RemoteObject.value` through `Option<serde_json::Value>`,
    // and serde's blanket `Option<T>` impl collapses a JSON `null` into
    // `None` -- so a query that legitimately evaluates to `null` at the top
    // level surfaces as "No value found" instead of `Value::Null`. Every
    // other `Value::Null` assertion in this file already nests inside an
    // object for exactly this reason; this pair didn't, and had never
    // actually run (blocked by an unrelated selector bug) until now.
    // `r##"..."##`, not `r#"..."#`: the id selector's literal `"#entity...`
    // contains the `"#` sequence, which would otherwise close the raw
    // string early (same trap as a `"#e05654"` colour code).
    let removed = eval_json(
        &harness,
        r##"(() => ({
            header: document.querySelector("#entity-table-presentation-fixture th[data-entity-column='contact']"),
            cell: document.querySelector("#entity-table-presentation-fixture td[data-entity-column='contact']"),
        }))()"##,
    )
    .await;
    assert_eq!(
        removed["header"],
        Value::Null,
        "hiding the contact column must remove its header"
    );
    assert_eq!(
        removed["cell"],
        Value::Null,
        "hiding the contact column must remove its cells"
    );
    // The chooser dropdown is still open from the hide click above --
    // toggling a `MenuCheckItem` only updates `preferences`, it never
    // touches `column_chooser_open` -- so no second trigger click is needed
    // (and would in fact TOGGLE THE DROPDOWN CLOSED, since the trigger's own
    // click handler flips `column_chooser_open` unconditionally, making the
    // very next item click land on a hidden `[role='menu']`).
    click(&harness, "[role='menu'] [data-entity-column='contact']").await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(
        eval_json(
            &harness,
            "!!document.querySelector(\"#entity-table-presentation-fixture th[data-entity-column='contact']\")",
        )
        .await
        .as_bool()
        .unwrap_or(false),
        "re-showing the contact column must restore its header"
    );

    assert_no_browser_errors(&harness, "EntityColumn primary/secondary presentation").await;
}

/// Typed summary-row emphasis (ldui-mqb): a caller classifies each row into
/// a narrow, framework-owned `EntityRowEmphasis` -- never a class-string
/// hook -- without touching any column renderer. Proves classification is
/// keyed to a row's identity rather than its rendered position (a sort that
/// moves the totals row must not move its classification), reads
/// identically in the compact single-cell presentation (they share one
/// `<tr>`), and composes with -- rather than fights -- the selected-row
/// background painted independently by `selection`.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn entity_table_row_emphasis_survives_sort_and_composes_with_selection() {
    let harness = harness_at("/components/entity-table-emphasis").await;
    begin_browser_error_capture(&harness).await;
    wait_for_selector(
        &harness,
        "#entity-emphasis-table tbody tr[data-entity-row-key]",
    )
    .await;

    // Initial classification: one row per variant, resolved purely from row
    // content. `data-entity-row-emphasis` and the framework-owned classes
    // land on the shared `<tr>`; no variant sets a background, so nothing
    // here would race the `bg-base-200` selection composes with later.
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const rows = Array.from(document.querySelectorAll('#entity-emphasis-table tbody tr[data-entity-row-key]'));
                const byKey = {};
                for (const row of rows) {
                    byKey[row.dataset.entityRowKey] = {
                        emphasis: row.dataset.entityRowEmphasis,
                        bold: row.classList.contains('font-semibold'),
                        warning: row.classList.contains('text-warning'),
                        muted: row.classList.contains('text-base-content/75'),
                        background: row.classList.contains('bg-base-200'),
                    };
                }
                return byKey;
            })()"#,
        )
        .await,
        json!({
            "emphasis-1": { "emphasis": "standard", "bold": false, "warning": false, "muted": false, "background": false },
            "emphasis-2": { "emphasis": "muted", "bold": false, "warning": false, "muted": true, "background": false },
            "emphasis-3": { "emphasis": "attention", "bold": true, "warning": true, "muted": false, "background": false },
            "emphasis-4": { "emphasis": "standard", "bold": false, "warning": false, "muted": false, "background": false },
            "emphasis-total": { "emphasis": "summary", "bold": true, "warning": false, "muted": false, "background": false },
        }),
        "each row must carry exactly the classification its own content implies"
    );

    // The Summary row's wide `<td>` cells all carry the framework's top-rule
    // accent border; a Standard row's cells do not.
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const ruled = cellSelector => Array.from(
                    document.querySelectorAll(cellSelector)
                ).every(cell => cell.classList.contains('border-t-(--border-width-accent)')
                    && cell.classList.contains('border-t-base-content'));
                return {
                    totalRuled: ruled('#entity-emphasis-table tbody tr[data-entity-row-key="emphasis-total"] td[data-entity-column]'),
                    standardRuled: ruled('#entity-emphasis-table tbody tr[data-entity-row-key="emphasis-1"] td[data-entity-column]'),
                };
            })()"#,
        )
        .await,
        json!({ "totalRuled": true, "standardRuled": false }),
        "only the Summary row's wide cells carry the totals top rule"
    );

    // Zebra composition: the fixture's table has `zebra=true`, so
    // `table-zebra` is painting alternating `tbody tr:nth-child` row
    // backgrounds via CSS the whole time these assertions have been
    // running. The Summary row's own classes/attribute -- text and border
    // only, never `background-color` -- must survive that untouched.
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const table = document.querySelector('#entity-emphasis-table table[data-entity-table-grid]');
                const row = document.querySelector('#entity-emphasis-table tbody tr[data-entity-row-key="emphasis-total"]');
                return {
                    zebraActive: table.classList.contains('table-zebra'),
                    emphasisAttribute: row.dataset.entityRowEmphasis,
                    bold: row.classList.contains('font-semibold'),
                };
            })()"#,
        )
        .await,
        json!({ "zebraActive": true, "emphasisAttribute": "summary", "bold": true }),
        "the Summary row's emphasis must hold while table-zebra striping is active"
    );

    // A sort on `amount` (the totals row holds the largest value) actually
    // moves the row: ascending puts it last, descending puts it first. Its
    // classification -- keyed by `row_key`, not index -- must follow it.
    click(&harness, "[data-entity-sort-column='amount']").await;
    let ascending_order = eval_json(
        &harness,
        "Array.from(document.querySelectorAll('#entity-emphasis-table tbody tr[data-entity-row-key]')).map(row => row.dataset.entityRowKey)",
    )
    .await;
    assert_eq!(
        ascending_order,
        json!([
            "emphasis-3",
            "emphasis-1",
            "emphasis-2",
            "emphasis-4",
            "emphasis-total"
        ]),
        "ascending amount must put the totals row last"
    );
    assert_eq!(
        eval_json(
            &harness,
            r#"document.querySelector('#entity-emphasis-table tbody tr[data-entity-row-key="emphasis-total"]').dataset.entityRowEmphasis"#,
        )
        .await,
        json!("summary"),
        "the totals row must stay classified Summary after moving to the last position"
    );

    click(&harness, "[data-entity-sort-column='amount']").await;
    let descending_order = eval_json(
        &harness,
        "Array.from(document.querySelectorAll('#entity-emphasis-table tbody tr[data-entity-row-key]')).map(row => row.dataset.entityRowKey)",
    )
    .await;
    assert_eq!(
        descending_order,
        json!([
            "emphasis-total",
            "emphasis-4",
            "emphasis-2",
            "emphasis-1",
            "emphasis-3"
        ]),
        "descending amount must put the totals row first"
    );
    assert_eq!(
        eval_json(
            &harness,
            r#"document.querySelector('#entity-emphasis-table tbody tr[data-entity-row-key="emphasis-total"]').dataset.entityRowEmphasis"#,
        )
        .await,
        json!("summary"),
        "the totals row must stay classified Summary after moving to the first position"
    );

    // Compact presentation: they are one shared `<tr>`, so shrinking below
    // the `lg:` breakpoint swaps which `<td>` is visible but the totals
    // row's compact wrapper cell must carry the same top-rule accent.
    harness
        .set_viewport(ViewportSize::TABLET)
        .await
        .expect("shrink to a compact-layout viewport");
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const row = document.querySelector('#entity-emphasis-table tbody tr[data-entity-row-key="emphasis-total"]');
                const compactCell = row.querySelector('td.lg\\:hidden');
                const wideCell = row.querySelector('td[data-entity-column="client"]');
                return {
                    compactVisible: getComputedStyle(compactCell).display !== 'none',
                    wideHidden: getComputedStyle(wideCell).display === 'none',
                    compactRuled: compactCell.classList.contains('border-t-(--border-width-accent)')
                        && compactCell.classList.contains('border-t-base-content'),
                    rowStillSummary: row.dataset.entityRowEmphasis === 'summary',
                    rowStillBold: row.classList.contains('font-semibold'),
                };
            })()"#,
        )
        .await,
        json!({
            "compactVisible": true,
            "wideHidden": true,
            "compactRuled": true,
            "rowStillSummary": true,
            "rowStillBold": true,
        }),
        "the compact summary row must carry the same emphasis treatment as the wide row"
    );
    harness
        .set_viewport(ViewportSize::SMALL)
        .await
        .expect("restore the wide-layout viewport");

    // Selection composes with emphasis rather than fighting it: selecting
    // the totals row paints the selected background alongside the emphasis
    // classes already asserted above, and neither ejects the other.
    click(
        &harness,
        "#entity-emphasis-table tbody tr[data-entity-row-key='emphasis-total'] td[data-entity-column='client']",
    )
    .await;
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const row = document.querySelector('#entity-emphasis-table tbody tr[data-entity-row-key="emphasis-total"]');
                return {
                    ariaSelected: row.getAttribute('aria-selected'),
                    selectedBackground: row.classList.contains('bg-base-200'),
                    stillBold: row.classList.contains('font-semibold'),
                    stillSummaryAttribute: row.dataset.entityRowEmphasis === 'summary',
                };
            })()"#,
        )
        .await,
        json!({
            "ariaSelected": "true",
            "selectedBackground": true,
            "stillBold": true,
            "stillSummaryAttribute": true,
        }),
        "selecting the totals row must add the selected background without disturbing its emphasis"
    );

    common::axe::assert_axe_clean(&harness, None, "entity table row emphasis").await;
    assert_no_browser_errors(&harness, "entity table row emphasis").await;
}

/// Interactive-row hover (ldui-jdzr): a row that would receive a click/
/// keyboard handler -- `on_row_activate` or `selection` -- gets the
/// framework's light-blue semantic hover background (`--color-table-filter`,
/// the same token the column-filter row already uses) across every visible
/// cell in both the wide and compact presentations, which share one `<tr>`.
/// Non-interactive rows get no hover class at all. Hover composes with row
/// emphasis (no `EntityRowEmphasis` variant sets a background -- ldui-mqb)
/// but is dropped outright, not merely out-specificity'd, once a row is
/// selected, so the selected background stays visually dominant under the
/// pointer -- see `entity_row_hover_class`'s doc comment in
/// `src/components/entity_table/selection.rs` for the full precedence
/// rationale.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn interactive_rows_get_the_framework_hover_and_selection_suppresses_it() {
    let harness = harness_at("/components/entity-table-emphasis").await;
    // Every harness page comes up with `chromiumoxide`'s touch emulation
    // force-enabled (a bug independent of `Harness::set_viewport`), which
    // makes Chromium report `(hover: hover)`/`(pointer: fine)` false and
    // drops every `hover:`-utility rule (Tailwind wraps them in `@media
    // (hover: hover)`) even though the CDP-dispatched pointer genuinely
    // puts the element in `:hover` -- see `force_desktop_hover_media`'s doc
    // comment for the full story (ldui-jdzr).
    force_desktop_hover_media(&harness).await;
    begin_browser_error_capture(&harness).await;
    wait_for_selector(
        &harness,
        "#entity-emphasis-table tbody tr[data-entity-row-key]",
    )
    .await;

    // Structural proof, no real mouse needed: this fixture wires
    // `selection`, so every row -- including the Muted/Attention/Summary
    // emphasis rows -- is interactive and carries the hover utility class
    // (plus its forced-colors compound) before anything is selected.
    let classes_by_key = eval_json(
        &harness,
        r#"(() => {
            const rows = Array.from(document.querySelectorAll('#entity-emphasis-table tbody tr[data-entity-row-key]'));
            const byKey = {};
            for (const row of rows) {
                byKey[row.dataset.entityRowKey] = {
                    hover: row.classList.contains('hover:bg-table-filter'),
                    forcedColorsHoverBg: row.classList.contains('forced-colors:hover:bg-[Highlight]'),
                    forcedColorsHoverText: row.classList.contains('forced-colors:hover:text-[HighlightText]'),
                };
            }
            return byKey;
        })()"#,
    )
    .await;
    assert_eq!(
        classes_by_key,
        json!({
            "emphasis-1": { "hover": true, "forcedColorsHoverBg": true, "forcedColorsHoverText": true },
            "emphasis-2": { "hover": true, "forcedColorsHoverBg": true, "forcedColorsHoverText": true },
            "emphasis-3": { "hover": true, "forcedColorsHoverBg": true, "forcedColorsHoverText": true },
            "emphasis-4": { "hover": true, "forcedColorsHoverBg": true, "forcedColorsHoverText": true },
            "emphasis-total": { "hover": true, "forcedColorsHoverBg": true, "forcedColorsHoverText": true },
        }),
        "every interactive, unselected row -- including each emphasis variant -- must carry the hover utility"
    );

    // Real-pointer proof: hovering an unselected row (odd position, off
    // this fixture's zebra stripe so nothing else could tint the paint)
    // actually resolves the `<tr>`'s own background-color to the
    // table-filter token's hex, not merely a class-list token.
    move_pointer_to_svg_fraction(
        &harness,
        "#entity-emphasis-table tbody tr[data-entity-row-key='emphasis-1']",
        0.5,
        0.5,
    )
    .await;
    let hovered_unselected_bg = eval_json(
        &harness,
        r#"getComputedStyle(document.querySelector('#entity-emphasis-table tbody tr[data-entity-row-key="emphasis-1"]')).backgroundColor"#,
    )
    .await;
    assert_eq!(
        hovered_unselected_bg,
        json!("rgb(229, 241, 251)"),
        "hovering an interactive, unselected row must paint the table-filter light-blue background"
    );

    // Selecting the same row must suppress the hover utility outright: the
    // class disappears from the row's class list, and re-hovering it no
    // longer resolves to the table-filter blue.
    click(
        &harness,
        "#entity-emphasis-table tbody tr[data-entity-row-key='emphasis-1'] td[data-entity-column='client']",
    )
    .await;
    let selected_state = eval_json(
        &harness,
        r#"(() => {
            const row = document.querySelector('#entity-emphasis-table tbody tr[data-entity-row-key="emphasis-1"]');
            return {
                ariaSelected: row.getAttribute('aria-selected'),
                selectedBackground: row.classList.contains('bg-base-200'),
                hoverClassPresent: row.classList.contains('hover:bg-table-filter'),
            };
        })()"#,
    )
    .await;
    assert_eq!(
        selected_state,
        json!({ "ariaSelected": "true", "selectedBackground": true, "hoverClassPresent": false }),
        "selecting a row must drop the hover utility class, not merely lose a specificity fight"
    );
    move_pointer_to_svg_fraction(
        &harness,
        "#entity-emphasis-table tbody tr[data-entity-row-key='emphasis-1']",
        0.5,
        0.5,
    )
    .await;
    let hovered_selected_bg = eval_json(
        &harness,
        r#"getComputedStyle(document.querySelector('#entity-emphasis-table tbody tr[data-entity-row-key="emphasis-1"]')).backgroundColor"#,
    )
    .await;
    assert_ne!(
        hovered_selected_bg,
        json!("rgb(229, 241, 251)"),
        "a selected row must stay legible under the pointer, never repainted table-filter blue by hover"
    );

    // Compact presentation: same shared `<tr>`, so shrinking below `lg:`
    // only swaps which `<td>` is visible -- the row-level hover still
    // resolves, and neither the wide nor the compact cell carries its own
    // background that could hide it, which is the reason this is a
    // row-level class rather than per-cell styling.
    harness
        .set_viewport(ViewportSize::TABLET)
        .await
        .expect("shrink to a compact-layout viewport");
    move_pointer_to_svg_fraction(
        &harness,
        "#entity-emphasis-table tbody tr[data-entity-row-key='emphasis-2']",
        0.5,
        0.5,
    )
    .await;
    let compact_hover = eval_json(
        &harness,
        r#"(() => {
            const row = document.querySelector('#entity-emphasis-table tbody tr[data-entity-row-key="emphasis-2"]');
            const compactCell = row.querySelector('td.lg\\:hidden');
            const wideCell = row.querySelector('td[data-entity-column="client"]');
            return {
                compactVisible: getComputedStyle(compactCell).display !== 'none',
                wideHidden: getComputedStyle(wideCell).display === 'none',
                compactCellOwnBackground: getComputedStyle(compactCell).backgroundColor,
                rowBackground: getComputedStyle(row).backgroundColor,
            };
        })()"#,
    )
    .await;
    assert_eq!(
        compact_hover["compactVisible"],
        json!(true),
        "the compact cell must be the one visible below the lg breakpoint"
    );
    assert_eq!(
        compact_hover["wideHidden"],
        json!(true),
        "the wide cell must be hidden below the lg breakpoint"
    );
    assert_eq!(
        compact_hover["compactCellOwnBackground"],
        json!("rgba(0, 0, 0, 0)"),
        "the compact cell must carry no background of its own -- the row's hover paint is what shows through"
    );
    assert_eq!(
        compact_hover["rowBackground"],
        json!("rgb(229, 241, 251)"),
        "the shared row's hover background must resolve identically in the compact presentation"
    );
    harness
        .set_viewport(ViewportSize::SMALL)
        .await
        .expect("restore the wide-layout viewport");

    // Non-interactive control: EntityTablePresentationFixture wires neither
    // `on_row_activate` nor `selection`, so its rows carry no hover utility
    // at all and hovering one leaves its background untouched.
    let presentation_harness = harness_at("/components/entity-table-presentation").await;
    begin_browser_error_capture(&presentation_harness).await;
    wait_for_selector(
        &presentation_harness,
        "#entity-table-presentation-fixture [data-entity-row-key='presentation-1']",
    )
    .await;
    let non_interactive_classes = eval_json(
        &presentation_harness,
        r#"document.querySelector('#entity-table-presentation-fixture [data-entity-row-key="presentation-1"]').classList.contains('hover:bg-table-filter')"#,
    )
    .await;
    assert_eq!(
        non_interactive_classes,
        json!(false),
        "a non-interactive row must carry no hover utility class"
    );
    move_pointer_to_svg_fraction(
        &presentation_harness,
        "#entity-table-presentation-fixture [data-entity-row-key='presentation-1']",
        0.5,
        0.5,
    )
    .await;
    let non_interactive_hover_bg = eval_json(
        &presentation_harness,
        r#"getComputedStyle(document.querySelector('#entity-table-presentation-fixture [data-entity-row-key="presentation-1"]')).backgroundColor"#,
    )
    .await;
    assert_ne!(
        non_interactive_hover_bg,
        json!("rgb(229, 241, 251)"),
        "hovering a non-interactive row must never paint the table-filter light-blue background"
    );
    assert_no_browser_errors(
        &presentation_harness,
        "entity table non-interactive hover control",
    )
    .await;

    common::axe::assert_axe_clean(&harness, None, "entity table interactive-row hover").await;
    assert_no_browser_errors(&harness, "entity table interactive-row hover").await;
}

/// Focused browser proof for EntityTable's page-size select identity
/// (ldui-kl55): the framework-owned rows-per-page `<select>` had no `id`/
/// `name` at all when the caller omitted `page_size_control_id`, and Office
/// satellites mounting several `EntityTable`s on one Setup page had no way
/// to tell the controls apart. `demo/src/demos/snapshot_table_page.rs`'s
/// `EntityTablePageSizeIdentityFixture` mounts two tables without an
/// override plus one with an explicit override.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn page_size_select_gets_unique_identity_without_an_override_and_honors_one() {
    let harness = harness_at("/components/entity-table-page-size-identity").await;
    wait_for_selector(
        &harness,
        "#entity-table-page-size-identity-fixture [data-entity-table-grid] tbody tr",
    )
    .await;
    begin_browser_error_capture(&harness).await;

    let identities = eval_json(
        &harness,
        r#"(() => {
            const describe = (testid) => {
                const root = document.querySelector(`[data-testid="${testid}"]`);
                const select = root.querySelector('[data-entity-page-size-control] select');
                const label = root.querySelector('label');
                return {
                    id: select.id,
                    name: select.name,
                    labelWrapsSelect: label != null && label.contains(select),
                    associatedLabelCount: select.labels ? select.labels.length : 0,
                };
            };
            return {
                a: describe('page-size-identity-table-a'),
                b: describe('page-size-identity-table-b'),
                c: describe('page-size-identity-table-c'),
            };
        })()"#,
    )
    .await;

    let a = &identities["a"];
    let b = &identities["b"];
    let c = &identities["c"];

    // Acceptance: without `page_size_control_id`, the select renders a
    // non-empty id AND name.
    assert!(
        a["id"].as_str().is_some_and(|id| !id.is_empty()),
        "table A's page-size select must render a non-empty id: {identities}"
    );
    assert!(
        a["name"].as_str().is_some_and(|name| !name.is_empty()),
        "table A's page-size select must render a non-empty name: {identities}"
    );
    assert_eq!(
        a["id"], a["name"],
        "the generated default must drive both id and name: {identities}"
    );

    // Acceptance: two or more tables mounted together receive unique values.
    assert_ne!(
        a["id"], b["id"],
        "two EntityTables without an override must not share a page-size select id: {identities}"
    );
    assert_ne!(
        a["name"], b["name"],
        "two EntityTables without an override must not share a page-size select name: {identities}"
    );

    // Acceptance: caller-supplied identity remains stable and honored.
    assert_eq!(
        c["id"],
        json!("page-size-identity-explicit-override"),
        "a caller-supplied page_size_control_id must be honored verbatim: {identities}"
    );
    assert_eq!(
        c["name"],
        json!("page-size-identity-explicit-override"),
        "a caller-supplied page_size_control_id must also drive name: {identities}"
    );

    // Acceptance: labels remain correctly associated (the select is nested
    // inside the visible `<label>`, so the implicit association holds
    // regardless of which id path — generated or override — is in play).
    for (name, table) in [("a", a), ("b", b), ("c", c)] {
        assert_eq!(
            table["labelWrapsSelect"],
            json!(true),
            "table {name}'s page-size select must remain inside its visible label: {identities}"
        );
        assert!(
            table["associatedLabelCount"]
                .as_u64()
                .is_some_and(|count| count >= 1),
            "table {name}'s page-size select must have at least one associated label: {identities}"
        );
    }

    common::axe::assert_axe_clean(&harness, None, "entity-table-page-size-identity").await;

    assert_no_browser_errors(&harness, "EntityTable page-size select identity").await;
}

/// ldui-z0n1 placed rows-per-page, pagination and the row range in the
/// footer, never the top toolbar. ldui-5oce (owner ruling, 4iiz-Office
/// production, 2026-09-22) then made that footer ONE row with three regions:
/// rows-per-page LEFT, the pager CENTERED under the table, and the
/// "Showing x-y of z" row range RIGHT-JUSTIFIED on that same row -- the
/// standard `EntityTable` configuration, not a per-page option. This proves
/// placement and containment by position/geometry, not by class names. The
/// select's id/name derivation, controlled preference callback, and
/// localized copy are unchanged and are covered separately by
/// `page_size_select_gets_unique_identity_without_an_override_and_honors_one`
/// and `controlled_preferences_reorder_columns_and_compose_sort_clauses`.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn rows_per_page_pager_and_row_range_share_one_footer_row_pager_centered() {
    let harness = harness_at("/components/client-snapshot-list").await;
    wait_for_selector(&harness, "[data-entity-table-grid] tbody tr").await;
    begin_browser_error_capture(&harness).await;

    let layout = eval_json(
        &harness,
        r#"(() => {
            const root = document.querySelector('[data-entity-table]');
            const toolbar = root.querySelector('[data-entity-table-toolbar]');
            const footer = root.querySelector('[data-entity-table-footer]');
            const group = footer.firstElementChild;
            const groupChildren = Array.from(group.children);
            const label = groupChildren[0];
            const pagination = groupChildren[1];
            const rowRangeCaption = groupChildren[2];
            const rowRangeSpan = footer.querySelector('[data-entity-row-range]');
            const select = label.querySelector('select');
            const r = el => el.getBoundingClientRect();
            const tableRect = r(root);
            const pagerRect = r(pagination);
            const rangeRect = r(rowRangeSpan);
            return {
                toolbarHasSelect: toolbar.querySelector('select') !== null,
                toolbarHasLabel: toolbar.querySelector('label') !== null,
                groupChildCount: groupChildren.length,
                labelTag: label.tagName.toLowerCase(),
                rowRangeTag: rowRangeSpan.tagName.toLowerCase(),
                labelWrapsSelect: select !== null && label.contains(select),
                rowRangeText: rowRangeSpan.textContent.trim(),
                paginationHasJoinClass: pagination.querySelector('.join') !== null,
                rowRangeIsThirdChild: group.children[2] === rowRangeCaption,
                // The row is `items-center`: the text span is shorter than the
                // pager buttons, so tops legitimately differ. Compare centers.
                sameRow: (() => {
                    const mid = rect => (rect.top + rect.bottom) / 2;
                    return Math.abs(mid(r(label)) - mid(pagerRect)) <= 1 &&
                        Math.abs(mid(rangeRect) - mid(pagerRect)) <= 1;
                })(),
                pagerCenterOffsetFromTableCenter: Math.abs(
                    (pagerRect.left + pagerRect.right) / 2 -
                    (tableRect.left + tableRect.right) / 2
                ),
                rangeRightOffsetFromTableRight: Math.abs(rangeRect.right - tableRect.right),
            };
        })()"#,
    )
    .await;

    assert_eq!(
        layout["toolbarHasSelect"],
        json!(false),
        "the rows-per-page select must not render in the top toolbar: {layout}"
    );
    assert_eq!(
        layout["toolbarHasLabel"],
        json!(false),
        "no rows-per-page label may remain in the top toolbar: {layout}"
    );
    assert_eq!(
        layout["groupChildCount"],
        json!(3),
        "the footer row must hold rows-per-page, the pager, and the row range: {layout}"
    );
    assert_eq!(
        layout["labelTag"],
        json!("label"),
        "the first footer-row child must be the rows-per-page label: {layout}"
    );
    assert_eq!(
        layout["rowRangeTag"],
        json!("span"),
        "the footer must retain its semantic row-range span: {layout}"
    );
    assert_eq!(
        layout["labelWrapsSelect"],
        json!(true),
        "the rows-per-page label must still wrap its select for label[for] association: {layout}"
    );
    assert!(
        layout["rowRangeText"]
            .as_str()
            .is_some_and(|text| text.contains(" of ")),
        "the third footer-row child must be the row-range text: {layout}"
    );
    assert_eq!(
        layout["paginationHasJoinClass"],
        json!(true),
        "the pagination wrapper must contain the Pagination join: {layout}"
    );
    assert_eq!(
        layout["rowRangeIsThirdChild"],
        json!(true),
        "the row range must sit in the footer row's third region: {layout}"
    );
    assert_eq!(layout["sameRow"], json!(true), "{layout}");
    assert!(
        layout["pagerCenterOffsetFromTableCenter"]
            .as_f64()
            .unwrap_or(f64::MAX)
            <= 4.0,
        "the pager must be centered under the table (ldui-5oce): {layout}"
    );
    assert!(
        layout["rangeRightOffsetFromTableRight"]
            .as_f64()
            .unwrap_or(f64::MAX)
            <= 4.0,
        "the row-range summary's right edge must align with the table's right edge (ldui-5oce): {layout}"
    );

    assert_no_browser_errors(&harness, "EntityTable footer rows-per-page placement").await;
}

/// ldui-ibjk: at a 390px viewport `EntityTable` switches to its compact
/// single-column row renderer, but the desktop `<colgroup>` (and the
/// `min-width` it drives on the scroll-region content wrapper) used to keep
/// sizing the table regardless -- the compact `<td>` is `lg:hidden`, but
/// hiding a cell does not stop its `<col>` track from claiming width. The
/// visible region therefore had to grow past the viewport and scroll
/// horizontally even though nothing was hidden past the fold. Assert the
/// compact table/row/cell and the scroll region all fit within the 390px
/// viewport with no horizontal overflow, that the compact card content and
/// its action button stay usable, and -- restoring the desktop viewport --
/// that the colgroup-driven geometry is byte-identical to before the resize.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn compact_layout_fits_the_viewport_and_desktop_colgroup_survives_unchanged() {
    let harness = harness_at("/components/client-snapshot-list").await;
    wait_for_selector(
        &harness,
        "[data-entity-table-grid] tbody tr[data-entity-row-key]",
    )
    .await;
    begin_browser_error_capture(&harness).await;

    let geometry = || {
        let harness = &harness;
        async move {
            eval_json(
                harness,
                r#"(() => {
                    const root = document.querySelector('[data-entity-table]');
                    const table = root.querySelector('[data-entity-table-grid]');
                    const content = table.parentElement;
                    const region = content.parentElement;
                    const headerCells = Array.from(table.querySelectorAll('thead tr:first-child th'));
                    const colgroup = table.querySelector('colgroup[data-table-column-tracks="stable"]');
                    const cols = colgroup ? Array.from(colgroup.querySelectorAll('col')) : [];
                    const firstRow = table.querySelector('tbody tr[data-entity-row-key]');
                    const compactCell = firstRow.querySelector(':scope > td:first-child');
                    const claimButton = firstRow.querySelector('[data-claim-row]');
                    const box = element => element.getBoundingClientRect();
                    const claimBox = claimButton ? box(claimButton) : null;
                    return {
                        viewportWidth: document.documentElement.clientWidth,
                        pageOverflows: document.documentElement.scrollWidth > document.documentElement.clientWidth,
                        colgroupPresent: colgroup !== null,
                        colCount: cols.length,
                        headerCount: headerCells.length,
                        contentMinWidthStyle: content.style.minWidth,
                        tableHasFixedClass: table.classList.contains('table-fixed'),
                        tableWidth: box(table).width,
                        contentWidth: box(content).width,
                        regionWidth: box(region).width,
                        regionScrollWidth: region.scrollWidth,
                        regionClientWidth: region.clientWidth,
                        rowWidth: box(firstRow).width,
                        compactCellWidth: box(compactCell).width,
                        compactCellTextLength: compactCell.textContent.trim().length,
                        claimVisible: claimBox !== null && claimBox.width > 0 && claimBox.height > 0,
                        claimRight: claimBox ? claimBox.right : null,
                    };
                })()"#,
            )
            .await
        }
    };

    // Desktop baseline: the colgroup pins one `<col>` per header column and
    // the content wrapper carries the matching forced `min-width`.
    let wide = geometry().await;
    assert_eq!(
        wide["colgroupPresent"],
        json!(true),
        "desktop must keep the stable colgroup: {wide}"
    );
    assert_eq!(
        wide["colCount"], wide["headerCount"],
        "desktop colgroup must have one track per header column: {wide}"
    );
    assert_ne!(
        wide["contentMinWidthStyle"],
        json!(""),
        "desktop content wrapper must keep its forced min-width: {wide}"
    );
    assert_eq!(
        wide["tableHasFixedClass"],
        json!(true),
        "desktop table must keep table-layout: fixed: {wide}"
    );

    harness
        .set_viewport(ViewportSize::new(390, 844))
        .await
        .expect("set compact viewport for the colgroup regression");
    tokio::time::sleep(Duration::from_millis(150)).await;

    let compact = geometry().await;
    assert_eq!(
        compact["colgroupPresent"],
        json!(false),
        "compact mode must not emit the desktop colgroup tracks: {compact}"
    );
    assert_eq!(
        compact["contentMinWidthStyle"],
        json!(""),
        "compact mode must not force the desktop content min-width: {compact}"
    );
    assert_eq!(
        compact["pageOverflows"],
        json!(false),
        "compact mode must not require horizontal page scrolling: {compact}"
    );
    let viewport_width = compact["viewportWidth"].as_f64().expect("viewport width");
    for (field, label) in [
        ("tableWidth", "table"),
        ("contentWidth", "content wrapper"),
        ("regionWidth", "scroll region"),
        ("rowWidth", "row"),
        ("compactCellWidth", "compact cell"),
    ] {
        let measured = compact[field]
            .as_f64()
            .unwrap_or_else(|| panic!("missing {field} in {compact}"));
        assert!(
            measured <= viewport_width + 0.5,
            "compact {label} width {measured} exceeds the 390px viewport ({viewport_width}): {compact}"
        );
    }
    let region_scroll_width = compact["regionScrollWidth"]
        .as_f64()
        .expect("region scrollWidth");
    let region_client_width = compact["regionClientWidth"]
        .as_f64()
        .expect("region clientWidth");
    assert!(
        region_scroll_width <= region_client_width + 0.5,
        "compact scroll region must not require horizontal scrolling: {compact}"
    );
    assert!(
        compact["compactCellTextLength"].as_u64().unwrap_or(0) > 0,
        "compact card must still render readable row content: {compact}"
    );
    assert_eq!(
        compact["claimVisible"],
        json!(true),
        "compact card's claim action must remain visible: {compact}"
    );
    assert!(
        compact["claimRight"].as_f64().unwrap_or(f64::INFINITY) <= viewport_width + 0.5,
        "compact card's claim action must stay within the viewport: {compact}"
    );

    // Restoring the desktop viewport must reproduce the exact original
    // colgroup-driven geometry -- proving the compact-mode fix left the
    // desktop path untouched.
    harness
        .set_viewport(ViewportSize::new(1280, 800))
        .await
        .expect("restore wide viewport after the compact colgroup regression");
    tokio::time::sleep(Duration::from_millis(150)).await;
    let wide_after = geometry().await;
    assert_eq!(
        wide_after, wide,
        "restoring the desktop viewport must reproduce byte-identical colgroup geometry"
    );

    assert_no_browser_errors(&harness, "EntityTable compact colgroup viewport fit").await;
}

/// `ldui-nz6d`: controlled checkbox multi-selection over a client snapshot.
///
/// Proves the four facts a pure state-machine test cannot reach: the header
/// checkbox's `indeterminate` DOM PROPERTY is actually set (it has no HTML
/// attribute, so a markup-only implementation is silently inert), header
/// selection covers only the rows currently displayed, accepted keys on
/// another page survive paging and are announced in the live region, and
/// keyboard Space operates a row checkbox exactly as a click does.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn entity_table_multi_selection_governs_only_the_displayed_page() {
    let harness = harness_at("/components/entity-table-multi-selection").await;
    begin_browser_error_capture(&harness).await;
    wait_for_selector(
        &harness,
        "#entity-multi-selection-table tbody tr[data-entity-row-key]",
    )
    .await;

    // Nothing selected: the header checkbox is unchecked, NOT indeterminate,
    // and the leading control column exists exactly once in the header.
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const header = document.querySelector('#entity-multi-selection-table [data-entity-selection-toggle="page"]');
                return {
                    checked: header.checked,
                    indeterminate: header.indeterminate,
                    state: header.closest('th').dataset.entitySelectionPageState,
                    headers: document.querySelectorAll('#entity-multi-selection-table th[data-entity-selection-header]').length,
                    rows: document.querySelectorAll('#entity-multi-selection-table tbody tr[data-entity-row-key]').length,
                    rowBoxes: document.querySelectorAll('#entity-multi-selection-table tbody [data-entity-selection-row]').length,
                    ariaSelected: Array.from(document.querySelectorAll('#entity-multi-selection-table tbody tr[aria-selected="true"]')).length,
                };
            })()"#,
        )
        .await,
        json!({
            "checked": false,
            "indeterminate": false,
            "state": "none",
            "headers": 1,
            "rows": 25,
            "rowBoxes": 25,
            "ariaSelected": 0,
        }),
        "an unselected 30-row dataset shows 25 displayed rows and a clean header checkbox"
    );

    // One row checkbox: ONE atomic proposal, and the header becomes
    // INDETERMINATE -- the DOM property, which is the only way the partial
    // state can exist at all.
    click(
        &harness,
        "#entity-multi-selection-table tbody [data-entity-selection-row='office-mx-01']",
    )
    .await;
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const header = document.querySelector('#entity-multi-selection-table [data-entity-selection-toggle="page"]');
                return {
                    checked: header.checked,
                    indeterminate: header.indeterminate,
                    state: header.closest('th').dataset.entitySelectionPageState,
                    proposals: Number(document.querySelector('[data-testid="entity-multi-proposals"]').textContent),
                    cause: document.querySelector('[data-testid="entity-multi-last-cause"]').textContent.trim(),
                    keys: document.querySelector('[data-testid="entity-multi-selected-keys"]').textContent.trim(),
                    ariaSelected: Array.from(document.querySelectorAll('#entity-multi-selection-table tbody tr[aria-selected="true"]')).map(row => row.dataset.entityRowKey),
                };
            })()"#,
        )
        .await,
        json!({
            "checked": false,
            "indeterminate": true,
            "state": "partial",
            "proposals": 1,
            "cause": "row:office-mx-01:true",
            "keys": "office-mx-01",
            "ariaSelected": ["office-mx-01"],
        }),
        "one selected row of twenty-five is indeterminate, not checked"
    );

    // Keyboard Space on a row checkbox behaves exactly as a click: one more
    // atomic proposal, no row activation.
    harness
        .page()
        .find_element(
            "#entity-multi-selection-table tbody [data-entity-selection-row='office-mx-02']",
        )
        .await
        .expect("find second row checkbox")
        .focus()
        .await
        .expect("focus second row checkbox");
    harness
        .press_key_sequence(&[Key::Space])
        .await
        .expect("keyboard-toggle the second row");
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => ({
                proposals: Number(document.querySelector('[data-testid="entity-multi-proposals"]').textContent),
                count: Number(document.querySelector('[data-testid="entity-multi-selected-count"]').textContent),
                cause: document.querySelector('[data-testid="entity-multi-last-cause"]').textContent.trim(),
            }))()"#,
        )
        .await,
        json!({ "proposals": 2, "count": 2, "cause": "row:office-mx-02:true" }),
        "Space on a row checkbox emits exactly one proposal, like a click"
    );

    // The header checkbox selects THE DISPLAYED PAGE: 25 keys, one atomic
    // proposal, and it is now checked rather than indeterminate.
    click(
        &harness,
        "#entity-multi-selection-table [data-entity-selection-toggle='page']",
    )
    .await;
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const header = document.querySelector('#entity-multi-selection-table [data-entity-selection-toggle="page"]');
                return {
                    checked: header.checked,
                    indeterminate: header.indeterminate,
                    state: header.closest('th').dataset.entitySelectionPageState,
                    proposals: Number(document.querySelector('[data-testid="entity-multi-proposals"]').textContent),
                    count: Number(document.querySelector('[data-testid="entity-multi-selected-count"]').textContent),
                    cause: document.querySelector('[data-testid="entity-multi-last-cause"]').textContent.trim(),
                };
            })()"#,
        )
        .await,
        json!({
            "checked": true,
            "indeterminate": false,
            "state": "all",
            "proposals": 3,
            "count": 25,
            "cause": "page:25:true",
        }),
        "the header covers the twenty-five displayed rows in ONE proposal, not twenty-five"
    );

    // Page 2 holds the remaining five rows. The header must read UNCHECKED
    // and NOT indeterminate there: twenty-five accepted keys live off this
    // page, and none of them may tint a checkbox that speaks for the rows in
    // front of the user. The live region says so out loud.
    click(&harness, "[data-entity-page='next']").await;
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const header = document.querySelector('#entity-multi-selection-table [data-entity-selection-toggle="page"]');
                return {
                    checked: header.checked,
                    indeterminate: header.indeterminate,
                    state: header.closest('th').dataset.entitySelectionPageState,
                    rows: document.querySelectorAll('#entity-multi-selection-table tbody tr[data-entity-row-key]').length,
                    count: Number(document.querySelector('[data-testid="entity-multi-selected-count"]').textContent),
                    summary: document.querySelector('#entity-multi-selection-table [data-entity-selection-summary]').textContent.trim(),
                };
            })()"#,
        )
        .await,
        json!({
            "checked": false,
            "indeterminate": false,
            "state": "none",
            "rows": 5,
            "count": 25,
            "summary": "25 rows selected, 25 of them not on this page",
        }),
        "off-page accepted keys must never tint the header checkbox"
    );

    // Selecting page 2 adds only its five keys; page 1's twenty-five are
    // carried through untouched.
    click(
        &harness,
        "#entity-multi-selection-table [data-entity-selection-toggle='page']",
    )
    .await;
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => ({
                count: Number(document.querySelector('[data-testid="entity-multi-selected-count"]').textContent),
                cause: document.querySelector('[data-testid="entity-multi-last-cause"]').textContent.trim(),
                summary: document.querySelector('#entity-multi-selection-table [data-entity-selection-summary]').textContent.trim(),
            }))()"#,
        )
        .await,
        json!({
            "count": 30,
            "cause": "page:5:true",
            "summary": "30 rows selected, 25 of them not on this page",
        }),
        "a page toggle preserves every accepted key outside the displayed page"
    );

    // Every checkbox names its own row, never the widget.
    let names = eval_json(
        &harness,
        r#"(() => ({
            header: document.querySelector('#entity-multi-selection-table [data-entity-selection-toggle="page"]').getAttribute('aria-label'),
            row: document.querySelector('#entity-multi-selection-table tbody [data-entity-selection-row]').getAttribute('aria-label'),
        }))()"#,
    )
    .await;
    assert_eq!(
        names["header"].as_str().expect("header name"),
        "Clear the selected rows on this page"
    );
    assert!(
        names["row"]
            .as_str()
            .expect("row name")
            .starts_with("Deselect office-mx conversation"),
        "a row checkbox must announce its own row: {names}"
    );

    assert_no_browser_errors(&harness, "entity table multi-selection").await;
}

/// `ldui-iyfa`: controlled, accessible row groups over a client snapshot.
///
/// Proves the facts a pure state-machine test cannot reach: that there is ONE
/// global column header and one filter row for every group, that the group
/// label is announced through table semantics rather than repeated in a data
/// cell, that a heading's `colspan` really matches the cells a data row
/// renders (a heading short by one desyncs the declared `<colgroup>` tracks --
/// `ldui-ibjk`), that collapsed children leave the DOM (and therefore the
/// accessibility tree) instead of being painted and hidden, that the row-range
/// summary counts records and never headings, and that keyboard focus survives
/// a collapse.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn entity_table_row_groups_are_accessible_and_never_inflate_counts() {
    let harness = harness_at("/components/entity-table-grouping").await;
    begin_browser_error_capture(&harness).await;
    wait_for_selector(
        &harness,
        "#entity-grouping-table tbody[data-entity-group] tr[data-entity-row-key]",
    )
    .await;

    // ONE global column header and ONE filter row, for three group sections.
    let structure = eval_json(
        &harness,
        r#"(() => {
            const table = document.querySelector('#entity-grouping-table [data-entity-table-grid]');
            const sections = Array.from(table.querySelectorAll('tbody[data-entity-group]'));
            const headings = Array.from(table.querySelectorAll('tr[data-entity-group-header] th'));
            return {
                theads: table.querySelectorAll('thead').length,
                filter_rows: table.querySelectorAll('[data-entity-column-filter-row]').length,
                sections: sections.length,
                group_keys: sections.map(section => section.dataset.entityGroup),
                heading_scopes: headings.map(th => th.getAttribute('scope')),
                labelled: sections.every(section => {
                    const id = section.getAttribute('aria-labelledby');
                    return !!id && !!section.querySelector(`#${id}`);
                }),
                heading_ids_unique:
                    new Set(headings.map(th => th.id)).size === headings.length,
            };
        })()"#,
    )
    .await;
    assert_eq!(structure["theads"], json!(1), "{structure}");
    assert_eq!(structure["filter_rows"], json!(1), "{structure}");
    assert_eq!(structure["sections"], json!(3), "{structure}");
    assert_eq!(
        structure["group_keys"],
        json!(["co-1", "co-2", "co-3"]),
        "{structure}"
    );
    assert_eq!(
        structure["heading_scopes"],
        json!(["colgroup", "colgroup", "colgroup"]),
        "the heading must be a colgroup-scoped header cell: {structure}"
    );
    assert_eq!(structure["labelled"], json!(true), "{structure}");
    assert_eq!(structure["heading_ids_unique"], json!(true), "{structure}");

    // The group identity is carried ONCE by the heading, never repeated as a
    // data cell -- which is the defect this bead removes.
    let no_repetition = eval_json(
        &harness,
        r#"(() => {
            const table = document.querySelector('#entity-grouping-table [data-entity-table-grid]');
            const labels = ['Ana Ruiz', 'Beto Cruz', 'Cami Lopez'];
            const cells = Array.from(table.querySelectorAll('tbody tr[data-entity-row-key] td'))
                .map(cell => cell.textContent.trim());
            return {
                repeated: cells.filter(text => labels.some(label => text.includes(label))).length,
                headings: Array.from(table.querySelectorAll('tr[data-entity-group-header] th'))
                    .map(th => th.textContent.trim()),
            };
        })()"#,
    )
    .await;
    assert_eq!(
        no_repetition["repeated"],
        json!(0),
        "no data cell may repeat the group label: {no_repetition}"
    );

    // The heading spans exactly the cells a data row renders, INCLUDING the
    // leading multi-selection control cell (ldui-ibjk).
    let spans = eval_json(
        &harness,
        r#"(() => {
            const table = document.querySelector('#entity-grouping-table [data-entity-table-grid]');
            const heading = table.querySelector('tr[data-entity-group-header] th');
            const row = table.querySelector('tbody tr[data-entity-row-key]');
            const rendered = Array.from(row.children)
                .filter(cell => getComputedStyle(cell).display !== 'none').length;
            const cols = table.querySelectorAll('colgroup col').length;
            return {
                colspan: Number(heading.getAttribute('colspan')),
                rendered,
                cols,
                heading_width: Math.round(heading.getBoundingClientRect().width),
                row_width: Math.round(row.getBoundingClientRect().width),
            };
        })()"#,
    )
    .await;
    assert_eq!(spans["colspan"], spans["cols"], "{spans}");
    assert_eq!(spans["colspan"], spans["rendered"], "{spans}");
    assert_eq!(spans["heading_width"], spans["row_width"], "{spans}");

    // Headings are presentation: they are not focusable, carry no row key, and
    // never enter the displayed-page selection population.
    let presentation = eval_json(
        &harness,
        r#"(() => {
            const table = document.querySelector('#entity-grouping-table [data-entity-table-grid]');
            const headings = Array.from(table.querySelectorAll('tr[data-entity-group-header]'));
            return {
                tabindex: headings.filter(row => row.hasAttribute('tabindex')).length,
                selected: headings.filter(row => row.hasAttribute('aria-selected')).length,
                row_keys: headings.filter(row => row.hasAttribute('data-entity-row-key')).length,
                checkboxes: headings.filter(row => row.querySelector('[data-entity-selection-row]')).length,
                group_toggles: table.querySelectorAll('[data-entity-selection-toggle="group"]').length,
            };
        })()"#,
    )
    .await;
    assert_eq!(presentation["tabindex"], json!(0), "{presentation}");
    assert_eq!(presentation["selected"], json!(0), "{presentation}");
    assert_eq!(presentation["row_keys"], json!(0), "{presentation}");
    assert_eq!(presentation["checkboxes"], json!(0), "{presentation}");
    assert_eq!(presentation["group_toggles"], json!(0), "{presentation}");

    // Selecting the displayed page selects the DATA rows and nothing else --
    // the six headings and their cells contribute no keys (ldui-nz6d).
    click(
        &harness,
        "#entity-grouping-table [data-entity-selection-toggle='page']",
    )
    .await;
    let selected = eval_json(
        &harness,
        r#"(() => ({
            count: Number(document.querySelector('[data-testid="entity-grouping-selected-count"]').textContent.trim()),
            rows: document.querySelectorAll('#entity-grouping-table tbody tr[data-entity-row-key]').length,
        }))()"#,
    )
    .await;
    assert_eq!(selected["count"], selected["rows"], "{selected}");

    // The row-range summary counts records, never headings.
    let summary_before = eval_json(
        &harness,
        r#"(() => document.querySelector('#entity-grouping-table [data-entity-table-footer] span.text-sm').textContent.trim())()"#,
    )
    .await;
    assert_eq!(
        summary_before,
        json!("Showing 1-18 of 18"),
        "{summary_before}"
    );

    // Collapse the first group from the keyboard-operable disclosure control.
    click(
        &harness,
        "#entity-grouping-table [data-entity-group-toggle='co-1']",
    )
    .await;
    let collapsed = eval_json(
        &harness,
        r#"(() => {
            const table = document.querySelector('#entity-grouping-table [data-entity-table-grid]');
            const section = table.querySelector('tbody[data-entity-group="co-1"]');
            const toggle = section.querySelector('[data-entity-group-toggle]');
            return {
                expanded: toggle.getAttribute('aria-expanded'),
                controls: toggle.getAttribute('aria-controls') === section.id,
                child_rows: section.querySelectorAll('tr[data-entity-row-key]').length,
                total_rows: table.querySelectorAll('tbody tr[data-entity-row-key]').length,
                sections: table.querySelectorAll('tbody[data-entity-group]').length,
                summary: document
                    .querySelector('#entity-grouping-table [data-entity-table-footer] span.text-sm')
                    .textContent.trim(),
                focus_inside: !!document.activeElement.closest('#entity-grouping-table'),
                focus_toggle: document.activeElement.dataset.entityGroupToggle || null,
            };
        })()"#,
    )
    .await;
    assert_eq!(collapsed["expanded"], json!("false"), "{collapsed}");
    assert_eq!(collapsed["controls"], json!(true), "{collapsed}");
    assert_eq!(
        collapsed["child_rows"],
        json!(0),
        "collapsed children must leave the DOM, not merely be hidden: {collapsed}"
    );
    assert_eq!(collapsed["total_rows"], json!(12), "{collapsed}");
    assert_eq!(
        collapsed["sections"],
        json!(3),
        "a collapsed group keeps its heading: {collapsed}"
    );
    assert_eq!(
        collapsed["summary"],
        json!("Showing 1-12 of 12"),
        "{collapsed}"
    );
    assert_eq!(
        collapsed["focus_inside"],
        json!(true),
        "focus must survive a collapse: {collapsed}"
    );
    assert_eq!(collapsed["focus_toggle"], json!("co-1"), "{collapsed}");

    // Expanding restores every filtered row.
    click(&harness, "[data-testid='entity-grouping-expand-all']").await;
    let expanded = eval_json(
        &harness,
        r#"(() => document.querySelectorAll('#entity-grouping-table tbody tr[data-entity-row-key]').length)()"#,
    )
    .await;
    assert_eq!(expanded, json!(18), "{expanded}");

    // Relabelling groups must not repartition or reorder them: labels are
    // display copy, keys are identity.
    click(&harness, "[data-testid='entity-grouping-relabel']").await;
    let relabelled = eval_json(
        &harness,
        r#"(() => {
            const table = document.querySelector('#entity-grouping-table [data-entity-table-grid]');
            return {
                keys: Array.from(table.querySelectorAll('tbody[data-entity-group]'))
                    .map(section => section.dataset.entityGroup),
                labels: Array.from(table.querySelectorAll('tr[data-entity-group-header] th'))
                    .map(th => th.textContent.trim()),
            };
        })()"#,
    )
    .await;
    assert_eq!(
        relabelled["keys"],
        json!(["co-1", "co-2", "co-3"]),
        "{relabelled}"
    );
    assert!(
        relabelled["labels"][0]
            .as_str()
            .is_some_and(|label| label.contains("(Field)")),
        "{relabelled}"
    );
    click(&harness, "[data-testid='entity-grouping-relabel']").await;

    // The export carries the group identity the visual table stopped
    // repeating: the label as a leading column cell, the stable key beside it.
    let exported = eval_json(
        &harness,
        r#"(() => ({
            cells: document.querySelector('[data-testid="entity-grouping-export-cells"]').textContent.trim(),
            keys: document.querySelector('[data-testid="entity-grouping-export-keys"]').textContent.trim(),
        }))()"#,
    )
    .await;
    let exported_keys = exported["keys"].as_str().unwrap_or_default();
    assert_eq!(exported_keys.split('|').count(), 18, "{exported}");
    assert!(exported_keys.starts_with("co-1|"), "{exported}");
    assert!(
        exported["cells"]
            .as_str()
            .is_some_and(|cells| cells.starts_with("Ana Ruiz|")),
        "{exported}"
    );

    // drift.js's button-without-btn rule, with its OWN exemption list, over
    // every button in the grouped table. Found by a consumer because the
    // text-scan guard excludes entity_table/ (ldui-n7zn).
    let exempt = audit_exempt_closest();
    let drift = eval_json(
        &harness,
        &format!(
            r#"(() => {{
                const buttons = [...document.querySelectorAll('#entity-grouping-table button')];
                return {{
                    toggles: document.querySelectorAll('#entity-grouping-table [data-entity-group-toggle]').length,
                    bare: buttons
                        .filter(b => !b.classList.contains('btn')
                            && !b.closest({exempt:?})
                            && !b.hasAttribute('data-pressable'))
                        .map(b => b.outerHTML.slice(0, 90)),
                }};
            }})()"#
        ),
    )
    .await;
    assert!(
        drift["toggles"].as_u64().unwrap_or(0) > 0,
        "the fixture must render group toggles, or this check proves nothing: {drift}"
    );
    assert_eq!(
        drift["bare"],
        json!([]),
        "every button in a grouped table carries .btn or data-pressable or sits in an \
         exempt ancestor, or ldui-audit counts it as drift on every consumer page: {drift}"
    );

    assert_no_browser_errors(&harness, "EntityTable row grouping").await;
}

/// `ldui-lx5t`: the opinionated controlled date filter.
///
/// Proves what a native predicate test structurally cannot: that ONE
/// declaration renders in both the header and the responsive panel without
/// colliding DOM IDs, that its accessible name says which column it filters,
/// that the control proposes rather than applies, that the responsive
/// active/clear affordances work, and that an unreadable restored value is
/// announced instead of silently reading as "no filter" -- which is what a
/// native date input does on its own, because the browser refuses to display
/// a value it cannot parse.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn entity_table_date_filter_is_controlled_localized_and_never_silently_empty() {
    let harness = harness_at("/components/entity-table-grouping").await;
    begin_browser_error_capture(&harness).await;
    wait_for_selector(
        &harness,
        "#entity-grouping-table [data-entity-filter-control='arrived']",
    )
    .await;

    // Header placement: one control, the caller's own ID verbatim, a real
    // native date input, and an accessible name naming its column.
    let header = eval_json(
        &harness,
        r#"(() => {
            const control = document.querySelector('#entity-grouping-table [data-entity-filter-control="arrived"]');
            const label = control.closest('label');
            return {
                total: document.querySelectorAll('[data-entity-filter-control="arrived"]').length,
                id: control.id,
                kind: control.dataset.entityFilterKind,
                placement: control.dataset.entityFilterPlacement,
                type: control.getAttribute('type'),
                labelFor: label.getAttribute('for'),
                accessibleName: label.querySelector('span.sr-only').textContent.trim(),
                column: control.closest('th')?.dataset.entityColumn,
                invalid: control.getAttribute('aria-invalid'),
                describedBy: control.getAttribute('aria-describedby'),
                value: control.value,
                rows: document.querySelectorAll('#entity-grouping-table tbody tr[data-entity-row-key]').length,
            };
        })()"#,
    )
    .await;
    assert_eq!(header["total"], json!(1), "{header}");
    assert_eq!(header["id"], json!("entity-grouping-arrived-filter"));
    assert_eq!(header["kind"], json!("date"), "{header}");
    assert_eq!(header["placement"], json!("header"), "{header}");
    assert_eq!(
        header["type"],
        json!("date"),
        "the shared Input date styling must emit a real native date control: {header}"
    );
    assert_eq!(header["labelFor"], header["id"], "{header}");
    assert_eq!(
        header["accessibleName"],
        json!("Arrived on or before"),
        "the name must say WHICH column, and must be the localized copy: {header}"
    );
    assert_eq!(header["column"], json!("arrived"), "{header}");
    assert_eq!(
        header["invalid"],
        Value::Null,
        "an empty filter is not an error: {header}"
    );
    assert_eq!(header["describedBy"], Value::Null, "{header}");
    assert_eq!(header["value"], json!(""), "{header}");
    assert_eq!(header["rows"], json!(18), "{header}");

    // Editing proposes an ATOMIC typed value: the complete resulting text, a
    // typed cause, and the column/control scope stamp.
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const control = document.querySelector('[data-entity-filter-control="arrived"]');
                control.value = '2026-08-05';
                control.dispatchEvent(new Event('input', { bubbles: true }));
                return true;
            })()"#,
        )
        .await,
        json!(true)
    );
    tokio::time::sleep(Duration::from_millis(150)).await;
    let edited = eval_json(
        &harness,
        r#"(() => ({
            proposal: document.querySelector('[data-testid="entity-grouping-date-proposal"]').textContent.trim(),
            accepted: document.querySelector('[data-testid="entity-grouping-arrived-value"]').textContent.trim(),
            control: document.querySelector('[data-entity-filter-control="arrived"]').value,
            groups: Array.from(document.querySelectorAll('#entity-grouping-table tbody[data-entity-group]'))
                .map(section => section.dataset.entityGroup),
            arrived: Array.from(document.querySelectorAll('#entity-grouping-table tbody td[data-entity-column="arrived"]'))
                .map(cell => cell.textContent.trim()),
        }))()"#,
    )
    .await;
    assert_eq!(
        edited["proposal"],
        json!("2026-08-05|Edited|arrived|entity-grouping-arrived-filter"),
        "{edited}"
    );
    assert_eq!(edited["accepted"], json!("2026-08-05"), "{edited}");
    assert_eq!(edited["control"], json!("2026-08-05"), "{edited}");
    let arrived_cells = edited["arrived"].as_array().expect("arrived cells").clone();
    assert!(!arrived_cells.is_empty(), "{edited}");
    assert!(
        arrived_cells
            .iter()
            .all(|cell| cell.as_str().is_some_and(|text| text <= "2026-08-05")),
        "the upper range end is inclusive and nothing past it survives: {edited}"
    );
    assert!(
        !arrived_cells.iter().any(|cell| cell == "--"),
        "a bounded date filter must exclude undated rows, not keep them: {edited}"
    );
    assert!(
        !edited["groups"]
            .as_array()
            .expect("groups")
            .iter()
            .any(|key| key == "co-3"),
        "a group the date filter emptied loses its heading with its rows: {edited}"
    );

    // An unreadable restored value is ANNOUNCED. Without this it would look
    // exactly like no filter -- the browser blanks a value it cannot parse --
    // while still hiding every row.
    click(
        &harness,
        "[data-testid='entity-grouping-restore-unreadable-date']",
    )
    .await;
    tokio::time::sleep(Duration::from_millis(150)).await;
    let unreadable = eval_json(
        &harness,
        r#"(() => {
            const control = document.querySelector('[data-entity-filter-control="arrived"]');
            const describedBy = control.getAttribute('aria-describedby');
            return {
                invalid: control.getAttribute('aria-invalid'),
                hook: control.dataset.entityFilterInvalid,
                errorClass: control.classList.contains('input-error'),
                description: describedBy ? document.getElementById(describedBy).textContent.trim() : null,
                controlValue: control.value,
                accepted: document.querySelector('[data-testid="entity-grouping-arrived-value"]').textContent.trim(),
                rows: document.querySelectorAll('#entity-grouping-table tbody tr[data-entity-row-key]').length,
            };
        })()"#,
    )
    .await;
    assert_eq!(unreadable["invalid"], json!("true"), "{unreadable}");
    assert_eq!(unreadable["hook"], json!("true"), "{unreadable}");
    assert_eq!(unreadable["errorClass"], json!(true), "{unreadable}");
    assert_eq!(
        unreadable["description"],
        json!("Enter an arrival date as YYYY-MM-DD"),
        "the description must be the caller's localized copy: {unreadable}"
    );
    assert_eq!(
        unreadable["controlValue"],
        json!(""),
        "the browser blanks an unreadable date value, which is precisely why \
         the error state has to carry the meaning: {unreadable}"
    );
    assert_eq!(unreadable["accepted"], json!("2026-02-30"), "{unreadable}");
    assert_eq!(unreadable["rows"], json!(0), "{unreadable}");

    // Responsive placement: the SAME declaration, a deterministically
    // suffixed ID, no duplicates, and an active-state clear affordance.
    harness
        .set_viewport(ViewportSize::new(390, 844))
        .await
        .expect("set compact viewport");
    tokio::time::sleep(Duration::from_millis(250)).await;
    let compact = eval_json(
        &harness,
        r#"(() => {
            const control = document.querySelector('[data-entity-filter-control="arrived"]');
            const ids = Array.from(document.querySelectorAll('[data-entity-filter-control]')).map(c => c.id);
            return {
                headerControls: document.querySelectorAll('[data-entity-column-filter-row] [data-entity-filter-control]').length,
                panelControls: document.querySelectorAll('[data-entity-responsive-filter-panel] [data-entity-filter-control]').length,
                id: control.id,
                placement: control.dataset.entityFilterPlacement,
                accessibleName: control.closest('label').querySelector('span.sr-only').textContent.trim(),
                labelFor: control.closest('label').getAttribute('for'),
                uniqueIds: new Set(ids).size === ids.length,
                clears: document.querySelectorAll('[data-entity-clear-filter="arrived"]').length,
                invalid: control.getAttribute('aria-invalid'),
            };
        })()"#,
    )
    .await;
    assert_eq!(compact["headerControls"], json!(0), "{compact}");
    assert_eq!(compact["panelControls"], json!(2), "{compact}");
    assert_eq!(
        compact["id"],
        json!("entity-grouping-arrived-filter-responsive"),
        "{compact}"
    );
    assert_eq!(compact["placement"], json!("responsive"), "{compact}");
    assert_eq!(compact["labelFor"], compact["id"], "{compact}");
    assert_eq!(
        compact["accessibleName"],
        json!("Arrived on or before"),
        "{compact}"
    );
    assert_eq!(compact["uniqueIds"], json!(true), "{compact}");
    assert_eq!(
        compact["clears"],
        json!(1),
        "an unreadable filter stays ACTIVE so the user can clear it: {compact}"
    );
    assert_eq!(compact["invalid"], json!("true"), "{compact}");

    // Clearing proposes the complete cleared value with its own typed cause.
    click(&harness, "[data-entity-clear-filter='arrived']").await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    let cleared = eval_json(
        &harness,
        r#"(() => ({
            proposal: document.querySelector('[data-testid="entity-grouping-date-proposal"]').textContent.trim(),
            accepted: document.querySelector('[data-testid="entity-grouping-arrived-value"]').textContent.trim(),
            invalid: document.querySelector('[data-entity-filter-control="arrived"]').getAttribute('aria-invalid'),
            clears: document.querySelectorAll('[data-entity-clear-filter="arrived"]').length,
            rows: document.querySelectorAll('#entity-grouping-table tbody tr[data-entity-row-key]').length,
        }))()"#,
    )
    .await;
    assert_eq!(
        cleared["proposal"],
        json!("|Cleared|arrived|entity-grouping-arrived-filter"),
        "the clear proposal carries the base control ID, not the \
         placement-suffixed DOM ID: {cleared}"
    );
    assert_eq!(cleared["accepted"], json!("(none)"), "{cleared}");
    assert_eq!(cleared["invalid"], Value::Null, "{cleared}");
    assert_eq!(cleared["clears"], json!(0), "{cleared}");
    assert_eq!(
        cleared["rows"],
        json!(18),
        "clearing the date restores every row, undated ones included: {cleared}"
    );

    assert_no_browser_errors(&harness, "EntityTable date filter").await;
}

// ── ldui-5in5 / ldui-g4nw / ldui-izkq ──

async fn choose_group_paging_page_size(harness: &pixelproof_web::Harness, value: &str) {
    choose_group_native_option(harness, "#group-paging-table-page-size", value).await;
}

async fn choose_group_paging_status(harness: &pixelproof_web::Harness, value: &str) {
    choose_group_native_option(harness, "#entity-group-paging-status-filter", value).await;
}

async fn choose_group_native_option(
    harness: &pixelproof_web::Harness,
    selector: &str,
    value: &str,
) {
    let expression = format!(
        r#"(() => {{
            const select = document.querySelector({selector:?});
            select.scrollIntoView({{block:'center', inline:'nearest'}});
            select.focus();
            return {{focused: document.activeElement === select,
                index: [...select.options].findIndex(option => option.value === {value:?})}};
        }})()"#
    );
    let option = eval_json(harness, &expression).await;
    assert_eq!(
        option["focused"], true,
        "native group select did not receive focus: {option}"
    );
    let index = option["index"].as_i64().expect("native option index");
    assert!(index >= 0, "missing {value:?} in {selector}");
    harness
        .press_key_sequence(&[Key::Space])
        .await
        .expect("open native group select");
    let mut keys = vec![Key::Home];
    keys.extend((0..index).map(|_| Key::ArrowDown));
    keys.push(Key::Enter);
    harness
        .press_key_sequence(&keys)
        .await
        .expect("commit native group selection");
    tokio::time::sleep(Duration::from_millis(250)).await;
    assert_eq!(
        eval_json(
            harness,
            &format!("document.querySelector({selector:?}).value")
        )
        .await,
        json!(value),
        "native selection was not adopted for {selector}"
    );
}

/// Everything one page of the grouped table currently shows.
///
/// Located entirely by stable data attributes: a positional query does not fail
/// when the layout changes, it silently starts describing a different element.
async fn group_paging_page_state(harness: &pixelproof_web::Harness) -> Value {
    eval_json(
        harness,
        r#"(() => {
            const root = document.querySelector('#entity-group-paging-table');
            const table = root.querySelector('[data-entity-table-grid]');
            const region = root.querySelector('[data-entity-focus-region]');
            const dataRows = Array.from(
                table.querySelectorAll('tbody tr[data-entity-row-key]')
            );
            const sections = Array.from(table.querySelectorAll('tbody[data-entity-group]'));
            const meta = section => {
                const cell = section.querySelector('[data-entity-group-meta]');
                const match = cell ? cell.textContent.trim().match(/\d+/) : null;
                return match ? Number(match[0]) : null;
            };
            return {
                rows: dataRows.length,
                region_bottom: region.getBoundingClientRect().bottom,
                max_row_bottom: dataRows.length
                    ? Math.max(...dataRows.map(row => row.getBoundingClientRect().bottom))
                    : null,
                groups: sections.map(section => section.dataset.entityGroup),
                continued: sections.map(section =>
                    section
                        .querySelector('tr[data-entity-group-header]')
                        .getAttribute('data-entity-group-continued') === 'true'),
                group_totals: sections.map(meta),
                range: root.querySelector('[data-entity-row-range]').textContent.trim(),
                pages: Array.from(root.querySelectorAll('[data-entity-page]'))
                    .map(button => button.dataset.entityPage)
                    .filter(value => /^\d+$/.test(value)),
            };
        })()"#,
    )
    .await
}

async fn go_to_group_paging_page(harness: &pixelproof_web::Harness, page: usize) {
    for _ in 0..500 {
        let current = eval_json(harness, "Number(document.querySelector('#entity-group-paging-table [aria-current=\"page\"]').dataset.entityPage)")
            .await.as_u64().expect("current grouped page") as usize;
        if current == page {
            return;
        }
        let direction = if current < page { "next" } else { "previous" };
        click(
            harness,
            &format!("#entity-group-paging-table [data-entity-page=\"{direction}\"]"),
        )
        .await;
    }
    panic!("group pager failed to reach page {page}");
}

fn page_rows(state: &Value) -> f64 {
    state["rows"]
        .as_f64()
        .unwrap_or_else(|| panic!("missing row count: {state}"))
}

/// The footer's `Showing {start}-{end} of {total}`, as numbers.
fn parse_row_range(state: &Value) -> (usize, usize, usize) {
    let range = state["range"]
        .as_str()
        .unwrap_or_else(|| panic!("missing row range: {state}"));
    let digits = range
        .split(|character: char| !character.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .map(|part| part.parse::<usize>().expect("row-range number"))
        .collect::<Vec<_>>();
    assert_eq!(
        digits.len(),
        3,
        "expected three numbers in the row range {range:?}"
    );
    (digits[0], digits[1], digits[2])
}

/// Visits every page by driving the NEXT control until it is disabled.
///
/// Deliberately not the numbered buttons: those come from
/// `page_window(current_page, total_pages, MAX_VISIBLE_PAGES)` and are a
/// sliding WINDOW, so at a small measured capacity they show seven of twenty-odd
/// pages. Enumerating from them silently visits a prefix of the table and every
/// aggregate computed over it is quietly wrong -- which is exactly how a
/// perfectly good page plan was accused of dropping rows.
async fn walk_group_paging_pages(harness: &pixelproof_web::Harness) -> Vec<Value> {
    let mut states = vec![group_paging_page_state(harness).await];
    // Bounded so a pager that never disables `next` fails as a test failure
    // rather than hanging the lane.
    for _ in 0..500 {
        let advanced = eval_json(
            harness,
            r#"(() => {
                const next = document.querySelector(
                    '#entity-group-paging-table [data-entity-page="next"]'
                );
                if (!next) return 'missing';
                if (next.disabled || next.getAttribute('aria-disabled') === 'true') {
                    return 'end';
                }
                return 'advanced';
            })()"#,
        )
        .await;
        match advanced.as_str() {
            Some("advanced") => {
                click(
                    harness,
                    "#entity-group-paging-table [data-entity-page=\"next\"]",
                )
                .await;
            }
            Some("end") => return states,
            other => panic!("the pager's next control was unusable: {other:?}"),
        }
        tokio::time::sleep(Duration::from_millis(120)).await;
        let next = group_paging_page_state(harness).await;
        assert_ne!(
            next["range"],
            states.last().unwrap()["range"],
            "Next did not advance the accepted page: {next}"
        );
        states.push(next);
    }
    panic!("the pager never reached a last page after 500 steps");
}

/// Asserts the visited pages partition rows `1..=total` exactly.
///
/// Three properties at once, and the third is the one that makes an incomplete
/// walk impossible to miss: each page's footer range must have the length the
/// page actually rendered, the ranges must be contiguous from 1, and the last
/// one must END at the total. A walk that stopped early fails on that last
/// check naming the page it stopped at.
fn assert_pages_partition_every_row(states: &[Value], total: usize) {
    assert!(!states.is_empty(), "no pages were visited");
    let mut expected_start = 1_usize;
    for (index, state) in states.iter().enumerate() {
        let (start, end, reported_total) = parse_row_range(state);
        let page = index + 1;
        assert_eq!(
            reported_total, total,
            "page {page} reports a different dataset total: {state}"
        );
        assert_eq!(
            start, expected_start,
            "page {page} does not continue the previous page's rows: {state}"
        );
        assert_eq!(
            end - start + 1,
            page_rows(state) as usize,
            "page {page}'s footer range does not describe the rows it rendered: {state}"
        );
        expected_start = end + 1;
    }
    assert_eq!(
        expected_start - 1,
        total,
        "the walk covered {} of {total} rows across {} pages -- the pages must partition every \
         displayed row, and the walk must reach the last one",
        expected_start - 1,
        states.len()
    );
}

/// ldui-r3pw: focus is observational, and either resize input changes only
/// the requested column's declared track. Full-width table slack must never be
/// copied back into the controlled model or redistributed across neighbors.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn resizing_one_column_preserves_every_neighbor_width() {
    let harness = harness_at("/components/entity-table-group-paging").await;
    begin_browser_error_capture(&harness).await;
    wait_for_selector(
        &harness,
        "#entity-group-paging-table th[data-entity-column='value'] [role='separator']",
    )
    .await;

    let geometry = || {
        let harness = &harness;
        async move {
            eval_json(
                harness,
                r#"(() => {
                    const root = document.querySelector('#entity-group-paging-table');
                    const headers = Array.from(root.querySelectorAll(
                        'thead th[data-entity-column]'
                    ));
                    const value = root.querySelector(
                        "th[data-entity-column='value'] [role='separator']"
                    );
                    const selection = root.querySelector(
                        'thead th[data-entity-selection-header]'
                    );
                    return {
                        widths: Object.fromEntries(headers.map(header => [
                            header.dataset.entityColumn,
                            header.getBoundingClientRect().width,
                        ])),
                        selection: selection.getBoundingClientRect().width,
                        table: root.querySelector('[data-entity-table-grid]')
                            .getBoundingClientRect().width,
                        valueNow: Number(value.getAttribute('aria-valuenow')),
                        valueMin: Number(value.getAttribute('aria-valuemin')),
                        active: document.activeElement === value,
                        preferences: JSON.parse(document.querySelector('[data-testid="group-paging-preferences"]').textContent),
                        proposals: Number(document.querySelector('[data-testid="group-paging-preference-proposals"]').textContent),
                    };
                })()"#,
            )
            .await
        }
    };
    let unchanged = |before: &Value, after: &Value, label: &str| {
        let before = before
            .as_f64()
            .unwrap_or_else(|| panic!("before {label}: {before}"));
        let after = after
            .as_f64()
            .unwrap_or_else(|| panic!("after {label}: {after}"));
        assert!(
            (after - before).abs() <= 0.75,
            "{label} changed during another column's resize: before={before}, after={after}"
        );
    };

    let before = geometry().await;
    let selector = "#entity-group-paging-table th[data-entity-column='value'] [role='separator']";
    harness
        .page()
        .find_element(selector)
        .await
        .expect("find Value resize separator")
        .focus()
        .await
        .expect("focus Value resize separator");
    tokio::time::sleep(Duration::from_millis(100)).await;
    let focused = geometry().await;
    assert_eq!(focused["active"], json!(true), "{focused}");
    assert_eq!(focused["preferences"], before["preferences"]);
    assert_eq!(focused["proposals"], before["proposals"]);
    assert_eq!(
        focused["valueNow"], before["valueNow"],
        "focus must not copy redistributed browser geometry into the model: before={before}, focused={focused}"
    );
    for column in ["measure", "status", "value"] {
        unchanged(
            &before["widths"][column],
            &focused["widths"][column],
            &format!("focused {column}"),
        );
    }
    unchanged(
        &before["selection"],
        &focused["selection"],
        "focused selection",
    );

    harness
        .press_key_sequence(&[Key::Home])
        .await
        .expect("keyboard-resize Value to its minimum");
    tokio::time::sleep(Duration::from_millis(100)).await;
    let keyboard = geometry().await;
    assert_eq!(
        keyboard["preferences"]["column_widths"]["value"],
        keyboard["valueNow"]
    );
    assert_eq!(keyboard["valueNow"], keyboard["valueMin"], "{keyboard}");
    assert!(
        (keyboard["widths"]["value"].as_f64().unwrap() - keyboard["valueMin"].as_f64().unwrap())
            .abs()
            <= 0.75,
        "the rendered Value track must match its controlled minimum: {keyboard}"
    );
    for column in ["measure", "status"] {
        unchanged(
            &before["widths"][column],
            &keyboard["widths"][column],
            &format!("keyboard {column}"),
        );
    }
    unchanged(
        &before["selection"],
        &keyboard["selection"],
        "keyboard selection",
    );

    drag_horizontal(&harness, selector, 64.0).await;
    let pointer = geometry().await;
    assert_eq!(
        pointer["preferences"]["column_widths"]["value"],
        pointer["valueNow"]
    );
    for field in ["sort", "hidden_columns", "page_size"] {
        assert_eq!(
            pointer["preferences"][field], before["preferences"][field],
            "resize changed {field}"
        );
    }
    assert_eq!(
        pointer["preferences"]["column_order"],
        json!(["measure", "status", "value"]),
        "resize normalization must preserve declared column order"
    );
    assert_eq!(
        pointer["valueNow"].as_u64(),
        keyboard["valueNow"].as_u64().map(|width| width + 64),
        "real pointer drag must start from the controlled width: keyboard={keyboard}, pointer={pointer}"
    );
    assert!(
        (pointer["widths"]["value"].as_f64().unwrap() - pointer["valueNow"].as_f64().unwrap())
            .abs()
            <= 0.75,
        "the pointer-resized track and controlled value diverged: {pointer}"
    );
    for column in ["measure", "status"] {
        unchanged(
            &before["widths"][column],
            &pointer["widths"][column],
            &format!("pointer {column}"),
        );
    }
    unchanged(
        &before["selection"],
        &pointer["selection"],
        "pointer selection",
    );
    for column in ["measure", "status"] {
        let selector = format!(
            "#entity-group-paging-table th[data-entity-column='{column}'] [role='separator']"
        );
        harness
            .page()
            .find_element(&selector)
            .await
            .unwrap()
            .focus()
            .await
            .unwrap();
        harness.press_key_sequence(&[Key::Home]).await.unwrap();
        tokio::time::sleep(Duration::from_millis(100)).await;
        let narrow = geometry().await;
        assert_eq!(
            narrow["preferences"]["column_widths"][column],
            json!(48),
            "{narrow}"
        );
        assert!(
            (narrow["widths"][column].as_f64().unwrap() - 48.0).abs() <= 0.75,
            "{narrow}"
        );
        unchanged(
            &pointer["widths"]["value"],
            &narrow["widths"]["value"],
            "Value after narrowing neighbor",
        );
    }
    assert_no_browser_errors(&harness, "isolated EntityTable resize").await;
}

/// ldui-5in5: a group that fits inside one page capacity is never split merely
/// to fill the previous page's remainder; one that cannot fit keeps the
/// existing continuation heading, and every count stays truthful either way.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn grouped_pages_keep_a_fitting_group_whole_and_stay_truthful() {
    let harness = harness_at("/components/entity-table-group-paging").await;
    begin_browser_error_capture(&harness).await;
    wait_for_selector(
        &harness,
        "#entity-group-paging-table tbody[data-entity-group] tr[data-entity-row-key]",
    )
    .await;
    let gear_choosers = eval_json(
        &harness,
        r#"(() => ['entity-group-paging-table',
                    'entity-group-paging-min-rows-table',
                    'entity-group-paging-neighbor-table'].map(id => {
            const root = document.querySelector(`#${id}`);
            const trigger = root.querySelector('[data-entity-column-chooser]');
            const controlled = document.getElementById(trigger.getAttribute('aria-controls'));
            return {
                id,
                presentation: trigger.dataset.entityColumnChooserPresentation,
                glyph: trigger.textContent.trim(),
                label: trigger.getAttribute('aria-label'),
                title: trigger.getAttribute('title'),
                controlsMenu: controlled?.getAttribute('role') === 'menu',
            };
        }))()"#,
    )
    .await;
    for chooser in gear_choosers.as_array().expect("gear chooser list") {
        assert_eq!(chooser["presentation"], json!("icon"), "{chooser}");
        assert_eq!(chooser["glyph"], json!("⚙"), "{chooser}");
        assert_eq!(chooser["label"], json!("Choose columns"), "{chooser}");
        assert_eq!(chooser["title"], chooser["label"], "{chooser}");
        assert_eq!(chooser["controlsMenu"], json!(true), "{chooser}");
    }

    // Open the standard gear using the real keyboard path, then enter its
    // registered Menu and establish a virtual active descendant. This keeps
    // the demo-specific visual request tied to the same accessible behavior
    // as the text presentation.
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const trigger = document.querySelector(
                    '#entity-group-paging-table [data-entity-column-chooser]'
                );
                trigger.focus();
                return document.activeElement === trigger;
            })()"#,
        )
        .await,
        json!(true)
    );
    harness
        .press_key_sequence(&[Key::Enter, Key::Tab, Key::Home])
        .await
        .expect("open and enter grouped table gear chooser");
    let opened_chooser = eval_json(
        &harness,
        r#"(() => {
            const trigger = document.querySelector(
                '#entity-group-paging-table [data-entity-column-chooser]'
            );
            const menu = document.getElementById(trigger.getAttribute('aria-controls'));
            return {
                expanded: trigger.getAttribute('aria-expanded'),
                focused: document.activeElement === menu,
                active: menu.getAttribute('aria-activedescendant'),
            };
        })()"#,
    )
    .await;
    assert_eq!(
        opened_chooser["expanded"],
        json!("true"),
        "{opened_chooser}"
    );
    assert_eq!(opened_chooser["focused"], json!(true), "{opened_chooser}");
    assert!(
        opened_chooser["active"]
            .as_str()
            .is_some_and(|id| !id.is_empty()),
        "Home did not highlight a registered chooser item: {opened_chooser}"
    );
    harness
        .press_key_sequence(&[Key::Escape])
        .await
        .expect("close grouped table gear chooser");
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const trigger = document.querySelector(
                    '#entity-group-paging-table [data-entity-column-chooser]'
                );
                return {
                    expanded: trigger.getAttribute('aria-expanded'),
                    focused: document.activeElement === trigger,
                };
            })()"#,
        )
        .await,
        json!({"expanded": "false", "focused": true})
    );
    // An explicit capacity, so the expected packing is arithmetic rather than a
    // measurement: 17 + 17 + 17 + 30 rows at 25 per page.
    choose_group_paging_page_size(&harness, "25").await;

    let first = group_paging_page_state(&harness).await;
    assert_eq!(
        first["pages"],
        json!(["1", "2", "3"]),
        "expected the first compact window of a four-page plan: {first}"
    );
    // 17 rows, not 25: the eight leftover slots stay empty because Durham fits
    // a page and must not be split to fill them. This is the whole bead.
    assert_eq!(page_rows(&first), 17.0, "{first}");
    assert_eq!(first["groups"], json!(["charlotte"]), "{first}");
    assert_eq!(first["continued"], json!([false]), "{first}");
    assert_eq!(
        first["range"], "Showing 1-17 of 81",
        "the footer must describe the rows actually rendered: {first}"
    );

    go_to_group_paging_page(&harness, 2).await;
    let second = group_paging_page_state(&harness).await;
    assert_eq!(page_rows(&second), 17.0, "{second}");
    assert_eq!(second["groups"], json!(["durham"]), "{second}");
    assert_eq!(
        second["continued"],
        json!([false]),
        "Durham starts whole, so its heading is not a continuation: {second}"
    );
    assert_eq!(second["range"], "Showing 18-34 of 81", "{second}");

    go_to_group_paging_page(&harness, 3).await;
    let third = group_paging_page_state(&harness).await;
    // Statewide holds 30 rows and CANNOT fit a 25-row page under any packing,
    // so it degrades honestly: it fills this page's remainder rather than
    // wasting eight rows for a split it cannot avoid.
    assert_eq!(page_rows(&third), 25.0, "{third}");
    assert_eq!(third["groups"], json!(["raleigh", "statewide"]), "{third}");
    assert_eq!(third["continued"], json!([false, false]), "{third}");
    assert_eq!(third["range"], "Showing 35-59 of 81", "{third}");

    go_to_group_paging_page(&harness, 4).await;
    let fourth = group_paging_page_state(&harness).await;
    assert_eq!(page_rows(&fourth), 22.0, "{fourth}");
    assert_eq!(fourth["groups"], json!(["statewide"]), "{fourth}");
    assert_eq!(
        fourth["continued"],
        json!([true]),
        "an oversized group keeps its clearly marked continuation heading: {fourth}"
    );
    assert_eq!(fourth["range"], "Showing 60-81 of 81", "{fourth}");

    // Filtering recomputes the group boundaries BEFORE paging: 8 + 8 + 8 open
    // rows fill 24 of 25, and Statewide's 15 open rows fit a page, so they move
    // whole rather than spending the single leftover slot.
    choose_group_paging_status(&harness, "Open").await;
    let filtered = group_paging_page_state(&harness).await;
    assert_eq!(filtered["pages"], json!(["1", "2"]), "{filtered}");
    assert_eq!(page_rows(&filtered), 24.0, "{filtered}");
    assert_eq!(
        filtered["groups"],
        json!(["charlotte", "durham", "raleigh"]),
        "{filtered}"
    );
    assert_eq!(filtered["range"], "Showing 1-24 of 39", "{filtered}");
    go_to_group_paging_page(&harness, 2).await;
    let filtered_second = group_paging_page_state(&harness).await;
    assert_eq!(page_rows(&filtered_second), 15.0, "{filtered_second}");
    assert_eq!(
        filtered_second["groups"],
        json!(["statewide"]),
        "{filtered_second}"
    );
    assert_eq!(
        filtered_second["continued"],
        json!([false]),
        "{filtered_second}"
    );
    assert_eq!(
        filtered_second["range"], "Showing 25-39 of 39",
        "{filtered_second}"
    );
    choose_group_paging_status(&harness, "").await;

    // Four 14-row groups at capacity 25 create four group-aware pages even
    // though uniform ceil(56 / 25) arithmetic predicts only three. Next must
    // clamp against the shared page plan or it becomes trapped on page 3.
    choose_group_paging_status(&harness, "Adversarial").await;
    let adversarial_pages = walk_group_paging_pages(&harness).await;
    assert_eq!(adversarial_pages.len(), 4, "{adversarial_pages:?}");
    assert_pages_partition_every_row(&adversarial_pages, 56);
    assert_eq!(
        adversarial_pages.last().unwrap()["range"],
        json!("Showing 43-56 of 56")
    );
    choose_group_paging_status(&harness, "").await;

    // Selection is computed over the resulting grouped page, not a second
    // recomputed window: the header checkbox selects exactly the 17 rows this
    // page renders.
    click(
        &harness,
        "#entity-group-paging-table [data-entity-selection-toggle=\"page\"]",
    )
    .await;
    tokio::time::sleep(Duration::from_millis(150)).await;
    let selected = eval_json(
        &harness,
        r#"document.querySelector('[data-testid="entity-group-paging-selected-count"]').textContent.trim()"#,
    )
    .await;
    assert_eq!(selected, json!("17"), "{selected}");

    // Auto paging obeys the same rule at whatever capacity it measures. The
    // capacity is a measurement, so the assertion is the RULE rather than a
    // hard-coded shape: a continuation may only ever belong to a group that is
    // larger than a page.
    choose_group_paging_page_size(&harness, "auto").await;

    let auto_geometry = || {
        let harness = &harness;
        async move {
            eval_json(
                harness,
                r#"(() => {
                    const root = document.querySelector('#entity-group-paging-table');
                    const region = root.querySelector('[data-entity-focus-region]');
                    const footer = root.querySelector('[data-entity-table-footer]');
                    const controls = footer.querySelector(
                        '[data-entity-table-footer-controls]'
                    );
                    const pageSize = footer.querySelector(
                        '[data-entity-page-size-control]'
                    );
                    const pager = footer.querySelector(
                        '[data-entity-table-pagination]'
                    );
                    const range = root.querySelector('[data-entity-row-range]');
                    const caption = range.parentElement;
                    const pageSlots = Array.from(
                        pager.querySelectorAll('[data-entity-page-slot]')
                    );
                    const placeholders = Array.from(
                        pager.querySelectorAll('[data-entity-page-placeholder]')
                    );
                    return {
                        rootHeight: root.getBoundingClientRect().height,
                        regionHeight: region.getBoundingClientRect().height,
                        regionBottom: region.getBoundingClientRect().bottom,
                        regionClientHeight: region.clientHeight,
                        regionScrollHeight: region.scrollHeight,
                        footerHeight: footer.getBoundingClientRect().height,
                        pagerHeight: pager.getBoundingClientRect().height,
                        footerClientWidth: footer.clientWidth,
                        footerScrollWidth: footer.scrollWidth,
                        sameControlRow:
                            pageSize.parentElement === pager.parentElement &&
                            Math.abs(pageSize.getBoundingClientRect().top -
                                pager.getBoundingClientRect().top) <= 0.5,
                        captionHeight: caption.getBoundingClientRect().height,
                        captionWidth: caption.getBoundingClientRect().width,
                        effective: Number(root.dataset.entityEffectivePageSize),
                        rows: root.querySelectorAll(
                            '[data-entity-table-grid] tr[data-entity-row-key]'
                        ).length,
                        groupHeadings: root.querySelectorAll(
                            '[data-entity-table-grid] tr[data-entity-group-header]'
                        ).length,
                        maxRowBottom: Math.max(...Array.from(root.querySelectorAll(
                            '[data-entity-table-grid] tr[data-entity-row-key]'
                        ), row => row.getBoundingClientRect().bottom)),
                        reservedSlots: pageSlots.length,
                        visibleSlots: pageSlots.filter(slot =>
                            slot.getClientRects().length > 0
                        ).length,
                        currentSlots: pageSlots.filter(slot =>
                            slot.getAttribute('aria-current') === 'page'
                        ).length,
                        visibleCurrentSlots: pageSlots.filter(slot =>
                            slot.getAttribute('aria-current') === 'page' &&
                            slot.getClientRects().length > 0
                        ).length,
                        placeholders: placeholders.length,
                        captionReservations: caption.querySelectorAll(
                            '[data-entity-row-range-reservation]'
                        ).length,
                        rangeHooks: caption.querySelectorAll('[data-entity-row-range]').length,
                        focusablePlaceholders: placeholders.filter(slot =>
                            slot.matches('button, a, input, select, textarea, [tabindex]')
                        ).length,
                    };
                })()"#,
            )
            .await
        }
    };
    let full_geometry = auto_geometry().await;
    assert_eq!(full_geometry["effective"], json!(2), "{full_geometry}");
    assert!(
        full_geometry["maxRowBottom"].as_f64().unwrap()
            <= full_geometry["regionBottom"].as_f64().unwrap() + 0.5,
        "Auto called a clipped data row fitted: {full_geometry}"
    );
    assert_eq!(full_geometry["reservedSlots"], json!(3), "{full_geometry}");
    assert_eq!(full_geometry["visibleSlots"], json!(3), "{full_geometry}");
    assert_eq!(full_geometry["currentSlots"], json!(1), "{full_geometry}");
    assert_eq!(
        full_geometry["visibleCurrentSlots"],
        json!(1),
        "{full_geometry}"
    );
    assert_eq!(full_geometry["sameControlRow"], json!(true));
    assert_eq!(full_geometry["placeholders"], json!(0), "{full_geometry}");
    assert_eq!(full_geometry["captionReservations"], json!(2));
    assert_eq!(full_geometry["rangeHooks"], json!(1));

    // Negative control for the clipping oracle: expand a real synthetic
    // heading enough to push the last data row below the region, observe the
    // oracle catch it, then restore the exact inline style before the
    // ResizeObserver's deferred measurement can turn the injection into state.
    let clipping_probe = eval_json(
        &harness,
        r#"(() => {
            const root = document.querySelector('#entity-group-paging-table');
            const region = root.querySelector('[data-entity-focus-region]');
            const heading = root.querySelector('tr[data-entity-group-header]');
            const rows = Array.from(root.querySelectorAll('tr[data-entity-row-key]'));
            const lastBottom = () => Math.max(
                ...rows.map(row => row.getBoundingClientRect().bottom)
            );
            const original = heading.getAttribute('style');
            const beforeHeight = heading.getBoundingClientRect().height;
            const beforeBottom = lastBottom();
            // Expand past the region's remaining slack, whatever the footer's
            // height leaves it (ldui-5oce shortened the footer by a row, and a
            // fixed 64px stopped reaching the region's bottom).
            const slack = Math.max(0, region.getBoundingClientRect().bottom - beforeBottom);
            const expansion = Math.ceil(slack) + 64;
            heading.style.height = `${beforeHeight + expansion}px`;
            void heading.offsetHeight;
            const expandedHeight = heading.getBoundingClientRect().height;
            const expandedBottom = lastBottom();
            const caught = expandedBottom > region.getBoundingClientRect().bottom + 0.5;
            if (original === null) heading.removeAttribute('style');
            else heading.setAttribute('style', original);
            void heading.offsetHeight;
            return {
                beforeHeight,
                expansion,
                expandedHeight,
                beforeBottom,
                expandedBottom,
                regionBottom: region.getBoundingClientRect().bottom,
                caught,
                restoredBottom: lastBottom(),
                restoredStyle: heading.hasAttribute('style')
                    ? heading.getAttribute('style')
                    : null,
                originalStyle: original,
            };
        })()"#,
    )
    .await;
    assert_eq!(clipping_probe["caught"], json!(true), "{clipping_probe}");
    assert!(
        clipping_probe["expandedHeight"].as_f64().unwrap()
            >= clipping_probe["beforeHeight"].as_f64().unwrap()
                + clipping_probe["expansion"].as_f64().unwrap()
                - 1.0,
        "the negative control did not expand a real group heading: {clipping_probe}"
    );
    assert!(
        (clipping_probe["restoredBottom"].as_f64().unwrap()
            - clipping_probe["beforeBottom"].as_f64().unwrap())
        .abs()
            <= 0.5,
        "the clipping negative control did not restore geometry: {clipping_probe}"
    );
    assert!(
        clipping_probe["restoredStyle"] == clipping_probe["originalStyle"]
            || (clipping_probe["originalStyle"] == Value::Null
                && clipping_probe["restoredStyle"] == json!("")),
        "the clipping negative control left inline style residue: {clipping_probe}"
    );

    let minimum_three = eval_json(
        &harness,
        r#"(() => {
            const root = document.querySelector('#entity-group-paging-min-rows-table');
            const region = root.querySelector('[data-entity-focus-region]');
            return {
                effective: Number(root.dataset.entityEffectivePageSize),
                rows: root.querySelectorAll(
                    '[data-entity-table-grid] tr[data-entity-row-key]'
                ).length,
                clientHeight: region.clientHeight,
                scrollHeight: region.scrollHeight,
            };
        })()"#,
    )
    .await;
    assert_eq!(minimum_three["effective"], json!(25), "{minimum_three}");
    assert_eq!(minimum_three["rows"], json!(17), "{minimum_three}");
    assert!(
        minimum_three["scrollHeight"].as_f64().unwrap()
            > minimum_three["clientHeight"].as_f64().unwrap() + 1.0,
        "a grouped fit below min_rows must retain the configured page and scroll: {minimum_three}"
    );

    // Capacity two encounters an odd group boundary on page nine: one final
    // Charlotte row and one first Durham row require TWO synthetic headings.
    // This is the browser counterpart to the worst-page native regression.
    for _ in 0..8 {
        click(
            &harness,
            "#entity-group-paging-table [data-entity-page=\"next\"]",
        )
        .await;
        tokio::time::sleep(Duration::from_millis(120)).await;
    }
    let boundary_geometry = auto_geometry().await;
    assert_eq!(boundary_geometry["rows"], json!(2), "{boundary_geometry}");
    assert_eq!(
        boundary_geometry["groupHeadings"],
        json!(2),
        "{boundary_geometry}"
    );
    assert!(
        boundary_geometry["maxRowBottom"].as_f64().unwrap()
            <= boundary_geometry["regionBottom"].as_f64().unwrap() + 0.5,
        "the two-heading transition page clipped a data row: {boundary_geometry}"
    );
    go_to_group_paging_page(&harness, 1).await;

    // The constrained fixture exercises the dangerous total-page transition,
    // not merely navigation within one total: filtering 81 rows to one must
    // not unwrap the footer and feed a larger capacity back into Auto sizing.
    choose_group_paging_status(&harness, "Single").await;
    let single_geometry = auto_geometry().await;
    assert_eq!(single_geometry["rows"], json!(1), "{single_geometry}");
    assert_eq!(
        single_geometry["reservedSlots"],
        json!(3),
        "{single_geometry}"
    );
    assert_eq!(
        single_geometry["placeholders"],
        json!(2),
        "{single_geometry}"
    );
    assert_eq!(
        single_geometry["focusablePlaceholders"],
        json!(0),
        "layout reservations must never become phantom keyboard controls: {single_geometry}"
    );
    assert_eq!(
        single_geometry["effective"], full_geometry["effective"],
        "filtering to one row changed Auto capacity: full={full_geometry}, one={single_geometry}"
    );
    for field in [
        "rootHeight",
        "regionHeight",
        "footerHeight",
        "pagerHeight",
        "captionHeight",
        "captionWidth",
    ] {
        let before = full_geometry[field].as_f64().expect("full geometry number");
        let after = single_geometry[field]
            .as_f64()
            .expect("single-row geometry number");
        assert!(
            (after - before).abs() <= 0.5,
            "filtering to one row changed {field}: full={full_geometry}, one={single_geometry}"
        );
    }

    choose_group_paging_status(&harness, "").await;
    let restored_geometry = auto_geometry().await;
    assert_eq!(
        restored_geometry["effective"], full_geometry["effective"],
        "restoring all rows changed Auto capacity: full={full_geometry}, restored={restored_geometry}"
    );
    assert_eq!(restored_geometry["reservedSlots"], json!(3));
    assert_eq!(restored_geometry["placeholders"], json!(0));
    for field in [
        "rootHeight",
        "regionHeight",
        "footerHeight",
        "pagerHeight",
        "captionHeight",
        "captionWidth",
    ] {
        let before = full_geometry[field].as_f64().expect("full geometry number");
        let after = restored_geometry[field]
            .as_f64()
            .expect("restored geometry number");
        assert!(
            (after - before).abs() <= 0.5,
            "restoring all rows changed {field}: full={full_geometry}, restored={restored_geometry}"
        );
    }

    // Locate a real wrapping threshold in this browser/font combination, then
    // test on both sides of it. A single hand-picked width can accidentally sit
    // far from the feedback edge and leave a variable caption undetected.
    let set_table_width = |width: usize| {
        let harness = &harness;
        async move {
            let expression = format!(
                r#"(() => {{
                    const root = document.querySelector('#entity-group-paging-table');
                    root.style.width = '{width}px';
                    return root.getBoundingClientRect().width;
                }})()"#
            );
            let _ = eval_json(harness, &expression).await;
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    };
    let mut transition = None;
    let mut previous: Option<(usize, f64)> = None;
    for width in (360..=872).step_by(16) {
        set_table_width(width).await;
        let state = auto_geometry().await;
        let footer_height = state["footerHeight"]
            .as_f64()
            .unwrap_or_else(|| panic!("missing footer height at {width}px: {state}"));
        if let Some((previous_width, previous_height)) = previous
            && (footer_height - previous_height).abs() > 0.5
        {
            transition = Some((previous_width, width));
            break;
        }
        previous = Some((width, footer_height));
    }
    let (before_wrap, after_wrap) =
        transition.expect("the width scan did not cross a real grouped-footer wrapping threshold");
    let mut threshold_widths = vec![
        before_wrap.saturating_sub(2),
        before_wrap,
        after_wrap,
        after_wrap + 2,
    ];
    threshold_widths.sort_unstable();
    threshold_widths.dedup();

    for width in threshold_widths {
        set_table_width(width).await;
        let full = auto_geometry().await;

        choose_group_paging_status(&harness, "Single").await;
        let single = auto_geometry().await;
        assert_eq!(single["rows"], json!(1), "width={width}: {single}");
        assert_eq!(single["reservedSlots"], full["reservedSlots"]);
        assert_eq!(single["captionReservations"], json!(2));
        assert_eq!(single["rangeHooks"], json!(1));
        assert_eq!(
            single["effective"], full["effective"],
            "width={width}: filter-to-one changed Auto capacity: full={full}, one={single}"
        );

        choose_group_paging_status(&harness, "Void").await;
        let empty = auto_geometry().await;
        assert_eq!(empty["rows"], json!(0), "width={width}: {empty}");
        assert_eq!(
            empty["effective"], full["effective"],
            "width={width}: filter-to-empty changed Auto capacity: full={full}, empty={empty}"
        );
        assert_eq!(empty["reservedSlots"], full["reservedSlots"]);
        assert_eq!(empty["captionReservations"], json!(2));
        assert_eq!(empty["rangeHooks"], json!(1));

        for (state_name, state) in [("one", &single), ("empty", &empty)] {
            for field in [
                "rootHeight",
                "regionHeight",
                "footerHeight",
                "pagerHeight",
                "captionHeight",
                "captionWidth",
            ] {
                let before = full[field]
                    .as_f64()
                    .unwrap_or_else(|| panic!("width={width}: full {field}: {full}"));
                let after = state[field]
                    .as_f64()
                    .unwrap_or_else(|| panic!("width={width}: {state_name} {field}: {state}"));
                assert!(
                    (after - before).abs() <= 0.5,
                    "width={width}: {state_name} changed {field}: full={full}, state={state}"
                );
            }
        }

        choose_group_paging_status(&harness, "").await;
        let restored = auto_geometry().await;
        assert_eq!(restored["effective"], full["effective"]);
        for field in [
            "rootHeight",
            "regionHeight",
            "footerHeight",
            "pagerHeight",
            "captionHeight",
            "captionWidth",
        ] {
            let before = full[field].as_f64().expect("full geometry number");
            let after = restored[field].as_f64().expect("restored geometry number");
            assert!(
                (after - before).abs() <= 0.5,
                "width={width}: restore changed {field}: full={full}, restored={restored}"
            );
        }
    }

    // Return to intrinsic width before walking every page; a deliberately
    // narrow threshold can validly trigger the configured-scroll fallback,
    // while this pass is the fitted-page oracle.
    let _ = eval_json(
        &harness,
        r#"(() => {
            const root = document.querySelector('#entity-group-paging-table');
            root.style.removeProperty('width');
            return root.getBoundingClientRect().width;
        })()"#,
    )
    .await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    let intrinsic_geometry = auto_geometry().await;
    assert_eq!(intrinsic_geometry["effective"], json!(2));

    let states = walk_group_paging_pages(&harness).await;
    // The partition proof, which also proves the WALK is complete -- see
    // `assert_pages_partition_every_row`. This assertion is the one that would
    // have caught the enumeration bug immediately, because it fails on the
    // first page whose range does not continue the previous one rather than
    // only in an aggregate sum at the end.
    assert_pages_partition_every_row(&states, 81);
    for (index, state) in states.iter().enumerate() {
        assert!(
            state["max_row_bottom"].as_f64().unwrap()
                <= state["region_bottom"].as_f64().unwrap() + 0.5,
            "Auto page {} clipped a data row: {state}",
            index + 1
        );
    }

    let capacity = states.iter().map(page_rows).fold(0.0_f64, f64::max);
    assert!(capacity > 0.0, "auto paging rendered no rows");
    for state in &states {
        let continued = state["continued"].as_array().expect("continued flags");
        let totals = state["group_totals"].as_array().expect("group totals");
        for (index, flag) in continued.iter().enumerate() {
            if flag != &json!(true) {
                continue;
            }
            let total = totals[index]
                .as_f64()
                .unwrap_or_else(|| panic!("group total missing: {state}"));
            assert!(
                total > capacity,
                "a group of {total} rows was split at a capacity of {capacity}, although it fits: \
                 {state}"
            );
        }
    }

    assert_no_browser_errors(&harness, "grouped page planning").await;
}

/// ldui-g4nw: a table with source rows and no matches must not claim the
/// provider is empty. The fixture overrides ONLY `no_rows` within
/// `EntityTableTexts`, exactly as a caller that predates `no_matching_rows`
/// does; its separate empty-range prop cannot change empty-state meaning.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn an_empty_projection_never_claims_the_provider_is_empty() {
    let harness = harness_at("/components/entity-table-group-paging").await;
    begin_browser_error_capture(&harness).await;
    wait_for_selector(
        &harness,
        "#entity-group-paging-table tbody[data-entity-group] tr[data-entity-row-key]",
    )
    .await;

    let empty_state = r#"(() => {
        const root = document.querySelector('#entity-group-paging-table');
        const cell = root.querySelector('[data-entity-empty-state]');
        const rowRange = root.querySelector('[data-entity-row-range]');
        const source = document
            .querySelector('[data-testid="entity-group-paging-source-count"]')
            .textContent.trim();
        return {
            present: cell !== null,
            kind: cell ? cell.dataset.entityEmptyState : null,
            text: cell ? cell.textContent.trim() : null,
            source,
            rows: root.querySelectorAll('tbody tr[data-entity-row-key]').length,
            row_range: rowRange ? rowRange.textContent.trim() : null,
            row_range_in_footer:
                rowRange?.closest('[data-entity-table-footer]') !== null,
            row_range_visible: rowRange ? rowRange.getClientRects().length > 0 : false,
            row_range_probe: rowRange?.dataset.emptyRangeProbe ?? null,
        };
    })()"#;

    let populated = eval_json(&harness, empty_state).await;
    assert_eq!(
        populated["present"],
        json!(false),
        "a populated table renders no empty state: {populated}"
    );

    // Source rows exist; the filter selects none of them.
    choose_group_paging_status(&harness, "Void").await;
    let filtered = eval_json(&harness, empty_state).await;
    assert_eq!(filtered["rows"].as_f64(), Some(0.0), "{filtered}");
    assert_eq!(filtered["source"], json!("81"), "{filtered}");
    assert_eq!(
        filtered["kind"],
        json!("filtered"),
        "source rows exist, so this is not provider-empty: {filtered}"
    );
    assert_eq!(
        filtered["text"],
        json!("No rows match the current filters"),
        "an overridden `no_rows` must not be reused for the filtered case: {filtered}"
    );
    assert_eq!(
        filtered["row_range"],
        json!("Activity rows 0 of 0"),
        "a filtered-empty projection must keep a truthful localized row range: {filtered}"
    );
    assert_eq!(filtered["row_range_in_footer"], json!(true), "{filtered}");
    assert_eq!(filtered["row_range_visible"], json!(true), "{filtered}");

    // Changing the caller's locale signal while the table remains empty must
    // update the existing footer node. A remount could make the text look
    // correct while quietly discarding state, so retain an explicit DOM probe.
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const range = document.querySelector(
                    '#entity-group-paging-table [data-entity-row-range]'
                );
                range.dataset.emptyRangeProbe = 'retained';
                return range.textContent.trim();
            })()"#,
        )
        .await,
        json!("Activity rows 0 of 0")
    );
    click(
        &harness,
        "[data-testid=\"entity-group-paging-empty-range-spanish\"]",
    )
    .await;
    tokio::time::sleep(Duration::from_millis(150)).await;
    let translated = eval_json(&harness, empty_state).await;
    assert_eq!(
        translated["row_range"],
        json!("Filas de actividad: 0 de 0"),
        "the empty footer did not react to the caller's locale signal: {translated}"
    );
    assert_eq!(translated["row_range_probe"], json!("retained"));

    // Now the provider itself is empty, and the caller's own sentence -- the
    // only provider-empty sentence this fixture overrides -- is the one that
    // appears.
    choose_group_paging_status(&harness, "").await;
    click(
        &harness,
        "[data-testid=\"entity-group-paging-drain-provider\"]",
    )
    .await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    let drained = eval_json(&harness, empty_state).await;
    assert_eq!(drained["source"], json!("0"), "{drained}");
    assert_eq!(drained["kind"], json!("provider"), "{drained}");
    assert_eq!(
        drained["text"],
        json!("No activity is present in this snapshot."),
        "the caller's single overridden string still owns the provider-empty case: {drained}"
    );
    assert_eq!(
        drained["row_range"],
        json!("Filas de actividad: 0 de 0"),
        "a provider-empty table must keep a truthful localized row range: {drained}"
    );
    assert_eq!(drained["row_range_in_footer"], json!(true), "{drained}");
    assert_eq!(drained["row_range_visible"], json!(true), "{drained}");

    click(
        &harness,
        "[data-testid=\"entity-group-paging-restore-provider\"]",
    )
    .await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_no_browser_errors(&harness, "empty-state semantics").await;
}

/// ldui-izkq: every generated selection checkbox carries a deterministic,
/// collision-safe `id` AND `name`, derived from the stable row key rather than
/// its position, across two tables mounted on one page.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn selection_checkboxes_carry_deterministic_ids_and_names() {
    let harness = harness_at("/components/entity-table-group-paging").await;
    begin_browser_error_capture(&harness).await;
    wait_for_selector(
        &harness,
        "#entity-group-paging-table tbody[data-entity-group] tr[data-entity-row-key]",
    )
    .await;

    let identity = r#"(() => {
        const describe = rootId => {
            const root = document.querySelector(rootId);
            const header = root.querySelector('[data-entity-selection-toggle="page"]');
            const rows = Array.from(root.querySelectorAll('[data-entity-selection-row]'));
            return {
                header_id: header.getAttribute('id'),
                header_name: header.getAttribute('name'),
                rows: rows.map(box => ({
                    key: box.dataset.entitySelectionRow,
                    id: box.getAttribute('id'),
                    name: box.getAttribute('name'),
                })),
            };
        };
        const primary = describe('#entity-group-paging-table');
        const neighbor = describe('#entity-group-paging-neighbor-table');
        const all = [primary, neighbor]
            .flatMap(table => [table.header_id, ...table.rows.map(row => row.id)]);
        return {
            primary,
            neighbor,
            total: all.length,
            unique: new Set(all).size,
            all_named: [primary, neighbor].every(table =>
                table.header_id === table.header_name &&
                table.rows.every(row => !!row.id && row.id === row.name)),
        };
    })()"#;

    let before = eval_json(&harness, identity).await;
    assert_eq!(
        before["all_named"],
        json!(true),
        "an id without a name leaves the control unaddressable as a form field: {before}"
    );
    assert_eq!(
        before["unique"], before["total"],
        "two controls on one page minted the same id: {before}"
    );
    assert_eq!(
        before["primary"]["header_id"],
        json!("group-paging-table-select-all"),
        "a caller-supplied prefix must win verbatim: {before}"
    );
    assert_eq!(
        before["primary"]["rows"][0]["id"],
        json!("group-paging-table-select-row-charlotte_2d01"),
        "a row id is the prefix plus the escape-encoded stable row key: {before}"
    );
    let neighbor_header = before["neighbor"]["header_id"]
        .as_str()
        .expect("neighbor header id");
    assert!(
        neighbor_header.starts_with("ldui-entity-table-"),
        "a table with no `control_id` must still mint a unique prefix: {before}"
    );

    // Sorting re-points every rendered position at a different row. The ids
    // must follow the KEYS, not the positions.
    click(
        &harness,
        "#entity-group-paging-table th[data-entity-column=\"value\"] [data-entity-sort-column]",
    )
    .await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    let after = eval_json(&harness, identity).await;
    let pairs = after["primary"]["rows"]
        .as_array()
        .expect("row identities after sorting");
    for row in pairs {
        let key = row["key"].as_str().expect("row key");
        let expected = format!("group-paging-table-select-row-{}", key.replace('-', "_2d"));
        assert_eq!(
            row["id"].as_str(),
            Some(expected.as_str()),
            "a row id stopped following its stable key after sorting: {after}"
        );
    }

    assert_no_browser_errors(&harness, "selection control identity").await;
}

/// ldui-o0iw: an external editor deletes the selected row and names the
/// successor; focus lands on it rather than falling to `<body>`.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn an_external_editor_can_request_focus_for_a_stable_successor() {
    let harness = harness_at("/components/entity-table-external-focus").await;
    begin_browser_error_capture(&harness).await;
    wait_for_selector(
        &harness,
        "#entity-external-focus-table tbody tr[data-entity-row-key]",
    )
    .await;

    let focus_state = r#"(() => {
        const active = document.activeElement;
        const row = active ? active.closest('[data-entity-row-key]') : null;
        const action = active ? active.closest('[data-entity-row-action]') : null;
        return {
            tag: active ? active.tagName.toLowerCase() : null,
            row: row ? row.dataset.entityRowKey : null,
            action: action ? action.getAttribute('data-entity-row-action') : null,
            region: active
                ? active.getAttribute('data-entity-focus-region') === 'true'
                : false,
            testid: active ? active.getAttribute('data-testid') : null,
            resolution: document
                .querySelector('[data-testid="entity-external-focus-resolution"]')
                .textContent.trim(),
            selected: document
                .querySelector('[data-testid="entity-external-focus-selected"]')
                .textContent.trim(),
            visible: Array.from(
                document.querySelectorAll('#entity-external-focus-table tbody tr[data-entity-row-key]')
            ).map(row => row.dataset.entityRowKey),
        };
    })()"#;

    // The editor's Delete button is destroyed with nothing -- it lives outside
    // the table -- but the ROW it deleted is, so without a request focus would
    // simply stay on the editor and the successor would never be reachable.
    click(&harness, "[data-testid=\"entity-external-focus-delete\"]").await;
    tokio::time::sleep(Duration::from_millis(250)).await;
    let after_delete = eval_json(&harness, focus_state).await;
    assert_eq!(after_delete["selected"], json!("ON-1004"), "{after_delete}");
    assert_eq!(
        after_delete["row"],
        json!("ON-1004"),
        "focus must land on the accepted successor, not on <body>: {after_delete}"
    );
    assert_eq!(after_delete["tag"], json!("tr"), "{after_delete}");
    assert_eq!(after_delete["resolution"], json!("1|row"), "{after_delete}");

    // Deleting the LAST row of the list falls back to the previous row, and the
    // request still resolves against the painted order.
    click(&harness, "[data-testid=\"entity-external-focus-delete\"]").await;
    tokio::time::sleep(Duration::from_millis(250)).await;
    let after_second = eval_json(&harness, focus_state).await;
    assert_eq!(after_second["selected"], json!("ON-1005"), "{after_second}");
    assert_eq!(after_second["row"], json!("ON-1005"), "{after_second}");
    assert_eq!(after_second["resolution"], json!("2|row"), "{after_second}");

    // A named row action is a distinct target and must be focused by identity.
    click(
        &harness,
        "[data-testid=\"entity-external-focus-delete-to-action\"]",
    )
    .await;
    tokio::time::sleep(Duration::from_millis(250)).await;
    let after_action = eval_json(&harness, focus_state).await;
    assert_eq!(after_action["selected"], json!("ON-1002"), "{after_action}");
    assert_eq!(after_action["row"], json!("ON-1002"), "{after_action}");
    assert_eq!(after_action["action"], json!("open"), "{after_action}");
    assert_eq!(
        after_action["resolution"],
        json!("3|row-action"),
        "{after_action}"
    );

    // A stale dataset/access scope is refused outright: nothing is focused, so
    // the control the user activated keeps focus.
    click(
        &harness,
        "[data-testid=\"entity-external-focus-request-stale\"]",
    )
    .await;
    tokio::time::sleep(Duration::from_millis(250)).await;
    let after_stale = eval_json(&harness, focus_state).await;
    assert_eq!(
        after_stale["resolution"],
        json!("4|stale-scope"),
        "{after_stale}"
    );
    assert_eq!(
        after_stale["testid"],
        json!("entity-external-focus-request-stale"),
        "a rejected request must not move focus: {after_stale}"
    );

    // Filtered away: the documented table-region fallback, never a positional
    // guess at whichever row now occupies that source index.
    choose_external_focus_status(&harness, "Active").await;
    let visible = eval_json(&harness, focus_state).await;
    assert_eq!(visible["visible"], json!(["ON-1001"]), "{visible}");
    click(
        &harness,
        "[data-testid=\"entity-external-focus-request-hidden\"]",
    )
    .await;
    tokio::time::sleep(Duration::from_millis(250)).await;
    let after_hidden = eval_json(&harness, focus_state).await;
    assert_eq!(
        after_hidden["resolution"],
        json!("5|table-region"),
        "{after_hidden}"
    );
    assert_eq!(
        after_hidden["region"],
        json!(true),
        "the fallback focuses the named table region: {after_hidden}"
    );
    assert_eq!(
        after_hidden["row"],
        Value::Null,
        "the fallback must never focus a row chosen by position: {after_hidden}"
    );

    assert_no_browser_errors(&harness, "external focus requests").await;
}

async fn choose_external_focus_status(harness: &pixelproof_web::Harness, value: &str) {
    let expression = format!(
        r#"(() => {{
            const select = document.querySelector('#entity-external-focus-status-filter');
            select.value = {value:?};
            select.dispatchEvent(new Event('change', {{ bubbles: true }}));
            return select.value;
        }})()"#
    );
    assert_eq!(eval_json(harness, &expression).await, json!(value));
    tokio::time::sleep(Duration::from_millis(250)).await;
}

/// Empty-state contrast (ldui-usqz): with zero matching rows the table
/// renders a single `td[data-entity-empty-state]` cell, and its muted text
/// must still clear WCAG AA. The cell used `text-base-content/65`, which
/// axe measured at 3.83:1 on a white theme (12px normal weight is not
/// large text, so 4.5:1 is required); the crate's AA-passed muted step is
/// 75% base-content. Proven by the same vendored axe-core the consumer's
/// gate runs, plus a direct class read so a future edit back to a lighter
/// step fails here before it fails downstream.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn empty_state_cell_clears_aa_contrast() {
    let harness = harness_at("/components/client-snapshot-list").await;
    begin_browser_error_capture(&harness).await;
    wait_for_selector(&harness, "[data-entity-table-grid] tbody tr").await;

    let searched = eval_json(
        &harness,
        r#"(() => {
            const search = document.querySelector('[data-filter-search] input');
            search.value = 'zzz-no-such-row-zzz';
            search.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' }));
            return true;
        })()"#,
    )
    .await;
    assert_eq!(searched, json!(true));
    wait_for_selector(&harness, "td[data-entity-empty-state]").await;

    let cell = eval_json(
        &harness,
        r#"(() => {
            const cell = document.querySelector('td[data-entity-empty-state]');
            const style = getComputedStyle(cell);
            return {
                classes: cell.className,
                text: cell.textContent.trim(),
                fontSize: style.fontSize,
                color: style.color,
            };
        })()"#,
    )
    .await;
    let classes = cell["classes"].as_str().unwrap_or_default();
    assert!(
        classes.split(' ').any(|c| c == "text-base-content/75"),
        "empty-state cell must use the AA-passed 75% muted step: {cell}"
    );
    assert!(
        !classes.contains("text-base-content/65"),
        "the 65% step measured 3.83:1 and must not return: {cell}"
    );

    common::axe::assert_axe_clean(&harness, None, "entity-table-empty-state").await;
    common::axe::assert_contrast_clean(
        &harness,
        Some("td[data-entity-empty-state]"),
        "the empty-state cell",
    )
    .await;
    assert_no_browser_errors(&harness, "entity table empty-state contrast").await;
}

/// Scroll-region keyboard reachability (ldui-0bwg). The viewport-fit fixture
/// has non-interactive rows (no `on_row_activate`, no `selection`), so with
/// 17 rows in a 180px budget the region scrolls and nothing inside it can
/// take focus: the region itself must be the tab stop (`tabindex="0"`,
/// focusable, axe `scrollable-region-focusable` clean). The interactive
/// client-snapshot list keeps `tabindex="-1"` because its rows already own
/// keyboard stops.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn scrolling_region_with_non_interactive_rows_is_keyboard_reachable() {
    let harness = harness_at("/components/entity-table-viewport-fit").await;
    wait_for_selector(
        &harness,
        "#entity-viewport-fit-fixture [data-entity-table-grid] tbody tr",
    )
    .await;
    begin_browser_error_capture(&harness).await;
    click(&harness, "[data-testid='viewport-fit-rows-17']").await;
    click(&harness, "[data-testid='viewport-fit-short']").await;
    tokio::time::sleep(Duration::from_millis(400)).await;

    let region = eval_json(
        &harness,
        r#"(() => {
            const region = document.querySelector('#entity-viewport-fit-fixture [data-entity-focus-region]');
            const rows = [...region.querySelectorAll('tbody tr')];
            region.focus();
            return {
                tabindex: region.getAttribute('tabindex'),
                scrolls: region.scrollHeight > region.clientHeight,
                focused: document.activeElement === region,
                interactiveRows: rows.filter(row => row.getAttribute('tabindex') === '0').length,
                role: region.getAttribute('role'),
                label: region.getAttribute('aria-label'),
            };
        })()"#,
    )
    .await;
    assert_eq!(
        region["scrolls"],
        json!(true),
        "fixture must scroll: {region}"
    );
    assert_eq!(
        region["interactiveRows"],
        json!(0),
        "fixture rows must be non-interactive: {region}"
    );
    assert_eq!(region["tabindex"], json!("0"), "{region}");
    assert_eq!(
        region["focused"],
        json!(true),
        "region.focus() must take focus: {region}"
    );
    assert_eq!(region["role"], json!("region"), "{region}");
    assert!(
        region["label"].as_str().is_some_and(|l| !l.is_empty()),
        "{region}"
    );

    common::axe::inject_axe(&harness).await;
    let scrollable = eval_json(
        &harness,
        r#"(async () => {
            const report = await axe.run(document.querySelector('#entity-viewport-fit-fixture'), {
                runOnly: { type: 'rule', values: ['scrollable-region-focusable'] },
                resultTypes: ['violations'],
            });
            return report.violations.map(v => ({
                id: v.id,
                nodes: v.nodes.map(node => ({ target: node.target, summary: node.failureSummary })),
            }));
        })()"#,
    )
    .await;
    assert_eq!(
        scrollable,
        json!([]),
        "scrollable-region-focusable must pass: {scrollable}"
    );
    assert_no_browser_errors(&harness, "viewport-fit region keyboard reachability").await;

    // Interactive rows: the region stays out of the tab order.
    let interactive = harness_at("/components/client-snapshot-list").await;
    wait_for_selector(&interactive, "[data-entity-table-grid] tbody tr").await;
    let interactive_stops = eval_json(
        &interactive,
        r#"(() => {
            const region = document.querySelector('[data-entity-focus-region]');
            const stops = [...region.querySelectorAll('tbody tr[tabindex="0"]')].length;
            return { tabindex: region.getAttribute('tabindex'), rowStops: stops };
        })()"#,
    )
    .await;
    assert_eq!(
        interactive_stops["tabindex"],
        json!("-1"),
        "{interactive_stops}"
    );
    assert!(
        interactive_stops["rowStops"].as_i64().unwrap_or(0) >= 1,
        "{interactive_stops}"
    );
}

/// Empty interactive pages have no row-owned keyboard stop (`ldui-qsia`).
/// The same mounted region must therefore move into the tab order while the
/// rows are absent, accept focus, pass axe's scroll-region rule, and return to
/// `tabindex="-1"` when interactive rows reappear.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn empty_interactive_table_moves_the_keyboard_stop_to_its_region_and_back() {
    let harness = harness_at("/components/entity-table-selection").await;
    harness
        .set_viewport(ViewportSize::new(390, 844))
        .await
        .expect("narrow viewport");
    begin_browser_error_capture(&harness).await;
    wait_for_selector(
        &harness,
        "#entity-selection-table tbody tr[data-entity-row-key]",
    )
    .await;

    let state = r#"(() => {
        const root = document.querySelector('#entity-selection-table');
        const region = root.querySelector('[data-entity-focus-region]');
        const rows = [...root.querySelectorAll('tbody tr[data-entity-row-key]')];
        return {
            tabindex: region.getAttribute('tabindex'),
            rows: rows.length,
            rowStops: rows.filter(row => row.getAttribute('tabindex') === '0').length,
            sameRegion: window.__lduiQsiaRegion === region,
            focused: document.activeElement === region,
        };
    })()"#;

    let initial = eval_json(
        &harness,
        r#"(() => {
            const root = document.querySelector('#entity-selection-table');
            const region = root.querySelector('[data-entity-focus-region]');
            window.__lduiQsiaRegion = region;
            const rows = [...root.querySelectorAll('tbody tr[data-entity-row-key]')];
            return {
                tabindex: region.getAttribute('tabindex'),
                rows: rows.length,
                rowStops: rows.filter(row => row.getAttribute('tabindex') === '0').length,
            };
        })()"#,
    )
    .await;
    assert_eq!(initial["rows"], json!(3), "{initial}");
    assert_eq!(initial["rowStops"], json!(3), "{initial}");
    assert_eq!(initial["tabindex"], json!("-1"), "{initial}");

    click(&harness, "[data-testid='entity-selection-empty']").await;
    wait_for_selector(
        &harness,
        "#entity-selection-table [data-entity-empty-state]",
    )
    .await;
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const region = document.querySelector(
                    '#entity-selection-table [data-entity-focus-region]'
                );
                region.focus();
                return document.activeElement === region;
            })()"#,
        )
        .await,
        json!(true),
        "the empty table region must accept focus"
    );
    let empty = eval_json(&harness, state).await;
    assert_eq!(empty["rows"], json!(0), "{empty}");
    assert_eq!(empty["rowStops"], json!(0), "{empty}");
    assert_eq!(empty["tabindex"], json!("0"), "{empty}");
    assert_eq!(empty["sameRegion"], json!(true), "{empty}");
    assert_eq!(empty["focused"], json!(true), "{empty}");

    common::axe::inject_axe(&harness).await;
    let scrollable = eval_json(
        &harness,
        r#"(async () => {
            const report = await axe.run(document.querySelector('#entity-selection-table'), {
                runOnly: { type: 'rule', values: ['scrollable-region-focusable'] },
                resultTypes: ['violations'],
            });
            return report.violations.map(v => ({
                id: v.id,
                nodes: v.nodes.map(node => ({ target: node.target, summary: node.failureSummary })),
            }));
        })()"#,
    )
    .await;
    assert_eq!(
        scrollable,
        json!([]),
        "the empty interactive table must pass scrollable-region-focusable: {scrollable}"
    );

    click(&harness, "[data-testid='entity-selection-restore']").await;
    wait_for_selector(
        &harness,
        "#entity-selection-table tbody tr[data-entity-row-key]",
    )
    .await;
    let restored = eval_json(&harness, state).await;
    assert_eq!(restored["rows"], json!(3), "{restored}");
    assert_eq!(restored["rowStops"], json!(3), "{restored}");
    assert_eq!(restored["tabindex"], json!("-1"), "{restored}");
    assert_eq!(restored["sameRegion"], json!(true), "{restored}");
    assert_no_browser_errors(&harness, "empty interactive EntityTable focus recovery").await;
}

/// Compact-row field labels clear AA on a narrow viewport (ldui-usqz, second
/// site). Below `lg` every row renders its compact presentation, whose
/// uppercase field labels used `text-base-content/60` (3.36:1): the
/// consumer's gate reported 45 color-contrast findings at 390x844, one per
/// visible row label. Now the AA-passed 75% step; proven by axe's
/// color-contrast rule scoped to the table at exactly that viewport.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn compact_row_labels_clear_aa_contrast_on_a_narrow_viewport() {
    let harness = harness_at("/components/client-snapshot-list").await;
    harness
        .set_viewport(ViewportSize::new(390, 844))
        .await
        .expect("narrow viewport");
    tokio::time::sleep(Duration::from_millis(400)).await;
    begin_browser_error_capture(&harness).await;
    wait_for_selector(&harness, "[data-entity-table-grid] tbody tr").await;

    let labels = eval_json(
        &harness,
        r#"(() => {
            const labels = [...document.querySelectorAll('[data-entity-table-grid] tbody tr td span.uppercase')]
                .filter(el => el.offsetParent !== null);
            return {
                visible: labels.length,
                weak: labels.filter(el => el.className.includes('text-base-content/60')).length,
                strong: labels.filter(el => el.className.includes('text-base-content/75')).length,
            };
        })()"#,
    )
    .await;
    assert!(
        labels["visible"].as_u64().unwrap_or(0) >= 1,
        "compact labels must render at 390px: {labels}"
    );
    assert_eq!(
        labels["weak"],
        json!(0),
        "the 60% step must not return: {labels}"
    );
    assert_eq!(
        labels["strong"], labels["visible"],
        "every compact label uses the 75% step: {labels}"
    );

    common::axe::assert_contrast_clean(
        &harness,
        Some("[data-entity-table-grid]"),
        "the compact table at 390x844",
    )
    .await;
    assert_no_browser_errors(&harness, "compact row label contrast").await;
}

/// Browser proof that the saved-filter badge row is NAMED by its visible
/// caption (`op-e6dsi`), and that the caption is absent while nothing is
/// saved.
///
/// The failure this exists to catch is silent: `aria-labelledby` pointing at
/// an id that does not resolve leaves the group with NO accessible name, and
/// nothing on screen looks wrong. So the assertion resolves the reference and
/// compares the resulting name to the caption's own rendered text -- the two
/// cannot agree by accident, and they cannot drift apart while one element
/// supplies both.
///
/// Also asserts the negative for `toolbar_leading`: a table that passes no
/// leading slot must emit no wrapper for it, so the nine consumer toolbars
/// that never opt in keep their exact shape.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn entity_table_saved_filter_badges_are_named_by_their_visible_caption() {
    let harness = harness_at("/components/entity-table-saved-filters").await;
    begin_browser_error_capture(&harness).await;
    wait_for_selector(&harness, "[data-entity-saved-filters-bar]").await;

    /// Contrast scoped to the saved-filters bar: axe `color-contrast` plus
    /// the button text axe files as unjudged (ldui-3kix).
    async fn bar_contrast(harness: &pixelproof_web::Harness) -> Value {
        common::axe::contrast_problems(harness, Some("[data-entity-saved-filters-bar]")).await
    }

    async fn snapshot(harness: &pixelproof_web::Harness) -> Value {
        eval_json(
            harness,
            r#"(() => {
                const table = document.querySelector('[data-testid="saved-filters-table"]');
                const bar = table.querySelector('[data-entity-saved-filters-bar]');
                const caption = bar.querySelector('[data-entity-saved-filters-caption]');
                const group = bar.querySelector('[data-entity-saved-filters-badges]');
                // Resolve the reference the way an assistive technology would.
                let resolvedName = null;
                let referenceResolves = null;
                if (group) {
                    const id = group.getAttribute('aria-labelledby');
                    const target = id ? document.getElementById(id) : null;
                    referenceResolves = target !== null;
                    resolvedName = target ? target.textContent.trim() : null;
                }
                return {
                    hasCaption: caption !== null,
                    captionText: caption ? caption.textContent.trim() : null,
                    hasGroup: group !== null,
                    groupRole: group ? group.getAttribute('role') : null,
                    referenceResolves,
                    resolvedName,
                    // display:contents on a role container risks being dropped
                    // from the accessibility tree, so the group must generate
                    // a real box.
                    groupDisplay: group ? getComputedStyle(group).display : null,
                    badgeCount: bar.querySelectorAll('[data-entity-saved-filter]').length,
                    leadingSlots: table.querySelectorAll('[data-entity-toolbar-leading]').length,
                    saveDisabled: bar.querySelector('[data-entity-saved-filters-open]').disabled,
                    groupAriaLabel: group ? group.getAttribute('aria-label') : null,
                    // ldui-q85o: the bar is the LEFT cluster of the one
                    // quick-action row; the table actions are its RIGHT cluster.
                    insideToolbar: bar.closest('[data-entity-table-toolbar]') !== null,
                    inLeadingCluster: bar.closest('[data-entity-quick-actions-leading]') !== null,
                    saveIsFirstControl: (() => {
                        const row = bar.closest('[data-entity-table-toolbar]');
                        const first = row ? row.querySelector('button, a, input, select') : null;
                        return first !== null && first.hasAttribute('data-entity-saved-filters-open');
                    })(),
                    trailingAfterLeading: (() => {
                        const lead = bar.closest('[data-entity-quick-actions-leading]');
                        const trail = lead ? lead.parentElement.querySelector('[data-entity-quick-actions-trailing]') : null;
                        if (!lead || !trail) return null;
                        return trail.getBoundingClientRect().left >= lead.getBoundingClientRect().right - 0.5;
                    })(),
                };
            })()"#,
        )
        .await
    }

    // Nothing saved yet: the empty hint stands alone, with no caption naming
    // an empty group.
    let initial = snapshot(&harness).await;
    assert_eq!(initial["badgeCount"], json!(0), "starts empty: {initial}");
    assert_eq!(
        initial["hasCaption"],
        json!(false),
        "no caption while nothing is saved: {initial}"
    );
    assert_eq!(
        initial["hasGroup"],
        json!(false),
        "no badge group while nothing is saved: {initial}"
    );
    assert_eq!(
        initial["leadingSlots"],
        json!(0),
        "a table passing no toolbar_leading must emit no wrapper for it: {initial}"
    );
    // ldui-q85o (owner ruling, 2026-09-22): ONE quick-action row. Save Filter
    // and the badges are its left cluster; + New / Export / Choose columns are
    // its right cluster.
    assert_eq!(
        initial["insideToolbar"],
        json!(true),
        "the saved-filters bar shares the one quick-action row: {initial}"
    );
    assert_eq!(
        initial["inLeadingCluster"],
        json!(true),
        "it is the row's left cluster: {initial}"
    );
    assert_eq!(
        initial["saveIsFirstControl"],
        json!(true),
        "Save Filter is the row's first control: {initial}"
    );
    assert_eq!(
        initial["trailingAfterLeading"],
        json!(true),
        "the table actions sit to the right of the saved-filters cluster: {initial}"
    );
    // ldui-q85o (owner ruling, 2026-09-22): Save Filter is ALWAYS enabled; a
    // click with nothing to save is a no-op rather than a disabled control
    // that would need a reason (ldui-p82h).
    assert_eq!(
        initial["saveDisabled"],
        json!(false),
        "Save Filter stays enabled with no filter set: {initial}"
    );
    click(&harness, "[data-entity-saved-filters-open]").await;
    tokio::time::sleep(Duration::from_millis(150)).await;
    let noop = eval_json(
        &harness,
        r#"(() => {
            const form = document.querySelector('[data-entity-saved-filters-form]');
            const dialog = form ? form.closest('dialog') : null;
            return {
                dialogFound: dialog !== null,
                dialogOpen: dialog ? dialog.open : null,
            };
        })()"#,
    )
    .await;
    assert_eq!(
        noop,
        json!({ "dialogFound": true, "dialogOpen": false }),
        "a click with nothing to save must not open the dialog: {noop}"
    );

    // Contrast AT REST: the empty-state hint is what renders now.
    let rest_contrast = bar_contrast(&harness).await;
    assert_eq!(
        rest_contrast,
        json!([]),
        "axe color-contrast must pass on the saved-filters bar at rest (the \
         empty hint shipped at text-base-content/60, 3.37:1): {rest_contrast}"
    );

    // Give the row a real filter value first, so the saved set is realistic,
    // then name it through the framework dialog.
    eval_json(
        &harness,
        r#"(() => {
            const s = document.querySelector('[data-entity-filter-control="status"][data-entity-filter-placement="header"]');
            s.value = 'Urgent';
            s.dispatchEvent(new Event('input', { bubbles: true }));
            s.dispatchEvent(new Event('change', { bubbles: true }));
            return true;
        })()"#,
    )
    .await;
    click(&harness, "[data-entity-saved-filters-open]").await;
    wait_for_selector(&harness, "[data-entity-saved-filters-name]").await;
    let name_input = harness
        .page()
        .find_element("[data-entity-saved-filters-name]")
        .await
        .expect("saved-filter name input");
    name_input.focus().await.expect("focus name input");
    name_input.type_str("Named set").await.expect("type name");
    click(&harness, "[data-entity-saved-filters-save]").await;
    wait_for_selector(&harness, "[data-entity-saved-filters-badges]").await;

    let saved = snapshot(&harness).await;
    assert_eq!(saved["badgeCount"], json!(1), "one badge saved: {saved}");
    assert_eq!(
        saved["saveDisabled"],
        json!(false),
        "with a filter set, Save Filter is enabled: {saved}"
    );
    // ldui-u2mx: drift.js's button-without-btn rule, using the rule's OWN
    // exemption list read from its source -- a hand-copied list is how this
    // guard first failed on the dialog backdrop, which the real rule exempts.
    let exempt = audit_exempt_closest();
    let bare = eval_json(
        &harness,
        &format!(
            r#"(() => [...document.querySelectorAll('[data-entity-saved-filters-bar] button')]
                .filter(b => !b.classList.contains('btn')
                    && !b.closest({exempt:?})
                    && !b.hasAttribute('data-pressable'))
                .map(b => b.outerHTML.slice(0, 80)))()"#
        ),
    )
    .await;
    assert_eq!(
        bare,
        json!([]),
        "every button in the bar carries .btn or data-pressable or sits in an \
         exempt ancestor, or ldui-audit counts it as button-without-btn drift on \
         every consumer page (ldui-u2mx): {bare}"
    );
    // ldui-q85o: no visible caption -- beside Save Filter the badges are
    // self-explanatory -- but the group keeps an accessible name.
    assert_eq!(
        saved["hasCaption"],
        json!(false),
        "no visible Filters caption in the quick-action row: {saved}"
    );
    assert_eq!(saved["groupRole"], json!("group"), "grouped: {saved}");
    assert_eq!(
        saved["groupAriaLabel"],
        json!("Saved filters"),
        "the badge group is named by aria-label with no caption to point at: {saved}"
    );
    assert_ne!(
        saved["groupDisplay"],
        json!("contents"),
        "a role container with display:contents risks being dropped from the \
         accessibility tree: {saved}"
    );
    let badge_remove = eval_json(
        &harness,
        r#"(() => {
            const badge = document.querySelector('[data-entity-saved-filter="Named set"]');
            const x = badge ? badge.querySelector('[data-entity-saved-filter-remove]') : null;
            return { hasX: x !== null, xLabel: x ? x.getAttribute('aria-label') : null };
        })()"#,
    )
    .await;
    assert_eq!(
        badge_remove,
        json!({ "hasX": true, "xLabel": "Remove filter Named set" }),
        "each badge carries its own x: {badge_remove}"
    );

    // Contrast AFTER SAVING: the badge row only exists now (4iiz-etl's axe
    // found the old caption at 3.37:1).
    let saved_contrast = bar_contrast(&harness).await;
    assert_eq!(
        saved_contrast,
        json!([]),
        "axe color-contrast must pass on the saved-filters badges: {saved_contrast}"
    );

    assert_no_browser_errors(&harness, "saved-filter badge caption").await;
}

/// Browser proof for the controlled saved-filters bar: a **Save Filter**
/// button names the current filter values in a dialog, the accepted set
/// becomes a left-justified toolbar badge with a working `x`, clicking the
/// badge re-applies its values to the filter row (proven by the rendered row
/// count), and exactly one badge stays marked active -- the one whose saved
/// values match the live filter row. The fixture's badge list is a
/// consumer-owned signal, so the flow is end-to-end through the proposals.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn entity_table_saved_filters_bar_saves_applies_and_deletes() {
    let harness = harness_at("/components/entity-table-saved-filters").await;
    begin_browser_error_capture(&harness).await;
    wait_for_selector(&harness, "[data-entity-saved-filters-bar]").await;

    async fn snapshot(harness: &pixelproof_web::Harness) -> Value {
        eval_json(
            harness,
            r#"(() => {
                const table = document.querySelector('[data-testid="saved-filters-table"]');
                const bar = table.querySelector('[data-entity-saved-filters-bar]');
                const badges = Array.from(bar.querySelectorAll('[data-entity-saved-filter]'))
                    .map(b => ({
                        name: b.getAttribute('data-entity-saved-filter'),
                        active: b.getAttribute('data-entity-saved-filter-active') === 'true',
                    }));
                // The rendered (filtered) row count is the observable proof
                // of what the filter row currently holds. Row-keyed trs
                // exclude the filter/empty header rows.
                const rows = table.querySelectorAll('tbody tr[data-entity-row-key]').length;
                const statusControl = table.querySelector('[data-entity-filter-control="status"]');
                const clientControl = table.querySelector('[data-entity-filter-control="client"]');
                return {
                    badgeCount: badges.length,
                    badges,
                    rows,
                    empty: bar.querySelector('[data-entity-saved-filters-empty]') !== null,
                    statusValue: statusControl ? statusControl.value : null,
                    statusPlacement: statusControl ? statusControl.getAttribute('data-entity-filter-placement') : null,
                    clientValue: clientControl ? clientControl.value : null,
                    leftAligned: bar.getBoundingClientRect().left <=
                        table.querySelector('[data-entity-table-toolbar]').getBoundingClientRect().left + 4,
                };
            })()"#,
        )
        .await
    }

    // Initially: no saved filters, the empty hint shows, the bar is on the
    // LEFT of the toolbar (before the caller actions / chooser), all 3 rows.
    let initial = snapshot(&harness).await;
    assert_eq!(initial["badgeCount"], json!(0), "starts empty: {initial}");
    assert_eq!(
        initial["empty"],
        json!(true),
        "empty hint renders: {initial}"
    );
    assert_eq!(initial["rows"], json!(3), "no filter: every row: {initial}");
    assert!(
        initial["leftAligned"].as_bool().unwrap_or(false),
        "the bar is left-justified at the toolbar start: {initial}"
    );

    // The controlled value only changes after the control's own change event
    // round-trips the proposal and the table re-renders its body. Wait on the
    // OBSERVED state rather than sleeping a fixed beat, so a slow re-render
    // cannot read a stale row count.
    async fn wait_state(
        harness: &pixelproof_web::Harness,
        rows: i64,
        status: Option<&str>,
        badges: i64,
    ) -> Value {
        let mut last = snapshot(harness).await;
        for _ in 0..40 {
            let status_ok = match status {
                Some(s) => last["statusValue"] == json!(s),
                None => true,
            };
            if last["rows"] == json!(rows) && last["badgeCount"] == json!(badges) && status_ok {
                return last;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
            last = snapshot(harness).await;
        }
        panic!(
            "saved-filter state never settled to rows={rows} status={status:?} badges={badges}: {last}"
        );
    }

    // Set a filter value (status select -> "Urgent") through its own control.
    // Dispatch both input and change so whichever the control listens to fires.
    eval_json(
        &harness,
        r#"(() => {
            const s = document.querySelector('[data-entity-filter-control="status"][data-entity-filter-placement="header"]');
            s.value = 'Urgent';
            s.dispatchEvent(new Event('input', { bubbles: true }));
            s.dispatchEvent(new Event('change', { bubbles: true }));
            return true;
        })()"#,
    )
    .await;
    let filtered = wait_state(&harness, 1, Some("Urgent"), 0).await;
    assert_eq!(filtered["statusValue"], json!("Urgent"), "{filtered}");

    // Save it under a name via the dialog.
    click(&harness, "[data-entity-saved-filters-open]").await;
    wait_for_selector(&harness, "[data-entity-saved-filters-name]").await;

    // ldui-eray (Office op-1yxvd): with the name still blank, the dialog's
    // Save is disabled AND says why through aria-describedby -- never a bare
    // `disabled=` the disabled-without-reason audit would name.
    async fn save_state(harness: &pixelproof_web::Harness) -> Value {
        eval_json(
            harness,
            r#"(() => {
                const b = document.querySelector('[data-entity-saved-filters-save]');
                const reason = (b.getAttribute('aria-describedby') || '')
                    .split(/\s+/).filter(Boolean)
                    .map(id => document.getElementById(id)?.textContent.trim() ?? '')
                    .filter(Boolean).join(' ');
                return {
                    disabled: b.disabled,
                    reason,
                    bare: b.hasAttribute('data-disabled-without-reason'),
                };
            })()"#,
        )
        .await
    }
    let blank = save_state(&harness).await;
    assert_eq!(
        blank,
        json!({ "disabled": true, "reason": "Enter a name", "bare": false }),
        "a blank name disables Save with the name_required reason"
    );

    let name_input = harness
        .page()
        .find_element("[data-entity-saved-filters-name]")
        .await
        .expect("saved-filter name input");
    name_input.focus().await.expect("focus name input");
    name_input.type_str("Urgent only").await.expect("type name");
    let named = save_state(&harness).await;
    assert_eq!(
        named,
        json!({ "disabled": false, "reason": "", "bare": false }),
        "a valid name with a filter value set enables Save with no reason"
    );
    click(&harness, "[data-entity-saved-filters-save]").await;
    let saved = wait_state(&harness, 1, Some("Urgent"), 1).await;
    assert_eq!(saved["badges"][0]["name"], json!("Urgent only"), "{saved}");
    assert_eq!(
        saved["badges"][0]["active"],
        json!(true),
        "the just-saved set matches the live filter row: {saved}"
    );

    // Clear the filter (select back to All = empty value) so the badge goes
    // inactive. Same input+change dispatch as the set step, and the header
    // placement selector so a responsive copy cannot absorb the gesture.
    eval_json(
        &harness,
        r#"(() => {
            const s = document.querySelector('[data-entity-filter-control="status"][data-entity-filter-placement="header"]');
            s.value = '';
            s.dispatchEvent(new Event('input', { bubbles: true }));
            s.dispatchEvent(new Event('change', { bubbles: true }));
            return true;
        })()"#,
    )
    .await;
    let cleared = wait_state(&harness, 3, Some(""), 1).await;
    assert_eq!(
        cleared["badges"][0]["active"],
        json!(false),
        "cleared row state no longer matches the saved set: {cleared}"
    );

    // Clicking the badge re-APPLIES the saved values to the filter row.
    click(&harness, "[data-entity-saved-filter-apply='Urgent only']").await;
    let applied = wait_state(&harness, 1, Some("Urgent"), 1).await;
    assert_eq!(
        applied["badges"][0]["active"],
        json!(true),
        "the applied badge becomes active again: {applied}"
    );
    assert_eq!(
        applied["statusValue"],
        json!("Urgent"),
        "badge click fills the filter row: {applied}"
    );

    // The badge's small `x` deletes it; the list returns to empty.
    click(&harness, "[data-entity-saved-filter-remove='Urgent only']").await;
    let deleted = wait_state(&harness, 1, Some("Urgent"), 0).await;
    assert_eq!(
        deleted["empty"],
        json!(true),
        "empty hint returns: {deleted}"
    );

    assert_no_browser_errors(&harness, "EntityTable saved filters bar").await;
}

/// 4iiz-Office op-rhlde: a vertical scroll inside the table's own region
/// (viewport-fit makes it a real scroller; any `scrollIntoView` of a row
/// control can move a non-fit one too) must not carry the column labels out
/// of view while the body stays. The header is sticky to the region's top
/// and paints above the body cells that scroll under it.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn column_labels_stay_pinned_when_the_region_scrolls() {
    let harness = harness_at("/components/entity-table-viewport-fit").await;
    wait_for_selector(
        &harness,
        "#entity-viewport-fit-fixture [data-entity-table-grid] tbody tr",
    )
    .await;
    begin_browser_error_capture(&harness).await;
    click(&harness, "[data-testid='viewport-fit-rows-17']").await;
    click(&harness, "[data-testid='viewport-fit-short']").await;
    tokio::time::sleep(Duration::from_millis(400)).await;

    let pinned = eval_json(
        &harness,
        r#"(async () => {
            const region = document.querySelector('#entity-viewport-fit-fixture [data-entity-focus-region]');
            const thead = region.querySelector('[data-entity-table-grid] thead');
            const label = thead.querySelector('th[data-entity-column]');
            const regionTop = () => region.getBoundingClientRect().top + region.clientTop;
            const before = thead.getBoundingClientRect().top - regionTop();
            region.scrollTop = 48;
            await new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)));
            const box = label.getBoundingClientRect();
            const hit = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
            return {
                scrolls: region.scrollHeight > region.clientHeight,
                scrollTop: region.scrollTop,
                before: Math.round(before),
                after: Math.round(thead.getBoundingClientRect().top - regionTop()),
                labelOnTop: hit !== null && label.contains(hit),
                position: getComputedStyle(thead).position,
            };
        })()"#,
    )
    .await;
    assert_eq!(
        pinned["scrolls"],
        json!(true),
        "fixture must scroll: {pinned}"
    );
    assert_eq!(
        pinned["scrollTop"],
        json!(48),
        "the region really scrolled, so the check below is not vacuous: {pinned}"
    );
    // At rest the header sits below the table's 1px top border; stuck, it
    // sits at the region's content edge. Either way it never leaves the top.
    let before = pinned["before"].as_i64().unwrap_or(99);
    let after = pinned["after"].as_i64().unwrap_or(99);
    assert!((0..=1).contains(&before), "{pinned}");
    assert!(
        (0..=1).contains(&after) && after <= before,
        "the header stays at the region's top after a 48px scroll: {pinned}"
    );
    assert_eq!(
        pinned["labelOnTop"],
        json!(true),
        "the column label paints above the body rows scrolling under it: {pinned}"
    );
    assert_eq!(pinned["position"], json!("sticky"), "{pinned}");
    assert_no_browser_errors(&harness, "sticky entity table header").await;
}

/// The three texts of every framework-built filter cell on the filter-row
/// fixture, read from the rendered controls by their stable hooks: the
/// `<label>`'s sr-only name, the text input's placeholder, and the select's
/// first ("All") option. Plus the identity facts a locale swap must not move.
async fn filter_row_copy(harness: &pixelproof_web::Harness) -> Value {
    eval_json(
        harness,
        r#"(() => {
            const root = document.querySelector('#entity-table-filter-row-fixture');
            const client = root.querySelector('[data-entity-filter-control="client"]');
            const status = root.querySelector('[data-entity-filter-control="status"]');
            return {
                clientId: client.id,
                clientKind: client.dataset.entityFilterKind,
                clientApply: client.dataset.entityFilterApply,
                clientLabel: client.closest('label').querySelector('span.sr-only').textContent.trim(),
                clientPlaceholder: client.getAttribute('placeholder'),
                clientValue: client.value,
                statusId: status.id,
                statusKind: status.dataset.entityFilterKind,
                statusLabel: status.closest('label').querySelector('span.sr-only').textContent.trim(),
                statusAll: status.querySelector('option').textContent.trim(),
                statusValue: status.value,
                headers: Array.from(root.querySelectorAll('thead tr:first-child th[data-entity-column]'))
                    .map(th => [th.dataset.entityColumn, th.textContent.trim()]),
                rows: root.querySelectorAll('tbody tr[data-entity-row-key]').length,
                rendered: root.querySelector('[data-testid="entity-filter-row-rendered-rows"]').textContent.trim(),
            };
        })()"#,
    )
    .await
}

/// ldui-xgj8: the framework-built filter cells must read the LIVE column
/// header. Office swaps its shell to Spanish by rebuilding its columns
/// signal and its `EntityAutoFilterTexts`; before this the `{column}` half
/// stayed English ("Filtrar Work type") because `EntityAutoFilters` froze
/// the header at construction. Identity (control ids, a value typed before
/// the swap) must survive the swap unchanged.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn entity_auto_filters_read_the_column_header_live_after_a_locale_swap() {
    let harness = harness_at("/components/entity-table-filter-row").await;
    begin_browser_error_capture(&harness).await;
    wait_for_selector(
        &harness,
        "#entity-table-filter-row-fixture [data-entity-filter-control='status']",
    )
    .await;

    let english = filter_row_copy(&harness).await;
    assert_eq!(
        english["clientId"],
        json!("filter-row-fixture-client-filter"),
        "{english}"
    );
    assert_eq!(
        english["statusId"],
        json!("filter-row-fixture-status-filter"),
        "{english}"
    );
    assert_eq!(english["clientKind"], json!("text"), "{english}");
    assert_eq!(english["statusKind"], json!("select"), "{english}");
    assert_eq!(english["clientLabel"], json!("Filter Client"), "{english}");
    assert_eq!(
        english["clientPlaceholder"],
        json!("Filter Client…"),
        "{english}"
    );
    assert_eq!(english["statusLabel"], json!("Filter Status"), "{english}");
    assert_eq!(english["statusAll"], json!("All (Status)"), "{english}");
    assert_eq!(english["rows"], json!(3), "{english}");

    // A value chosen BEFORE the swap: the select proposes, the auto path
    // accepts, one row survives.
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const status = document.querySelector('#entity-table-filter-row-fixture [data-entity-filter-control="status"]');
                status.value = 'Urgent';
                status.dispatchEvent(new Event('change', { bubbles: true }));
                return status.value;
            })()"#,
        )
        .await,
        json!("Urgent")
    );
    tokio::time::sleep(Duration::from_millis(150)).await;
    let narrowed = filter_row_copy(&harness).await;
    assert_eq!(narrowed["statusValue"], json!("Urgent"), "{narrowed}");
    assert_eq!(narrowed["rows"], json!(1), "{narrowed}");

    // The consumer's language toggle rebuilds the columns signal (Spanish
    // headers, same ids) AND swaps the texts, exactly as Office does.
    click(
        &harness,
        "#entity-table-filter-row-fixture [data-testid='entity-filter-row-toggle-language']",
    )
    .await;
    let spanish = filter_row_copy(&harness).await;
    let headers = spanish["headers"].as_array().expect("header cells").clone();
    assert_eq!(headers.len(), 2, "{spanish}");
    for (id, expected) in [("client", "Nombre"), ("status", "Estado")] {
        let text = headers
            .iter()
            .find(|cell| cell[0] == id)
            .and_then(|cell| cell[1].as_str())
            .unwrap_or_default();
        assert!(
            text.contains(expected),
            "the table itself rendered the swapped {id} header ({expected}): {spanish}"
        );
    }
    assert_eq!(
        spanish["clientLabel"],
        json!("Filtrar Nombre"),
        "the accessible name must carry the LIVE header, not the one at build: {spanish}"
    );
    assert_eq!(
        spanish["clientPlaceholder"],
        json!("Filtrar Nombre…"),
        "{spanish}"
    );
    assert_eq!(spanish["statusLabel"], json!("Filtrar Estado"), "{spanish}");
    assert_eq!(
        spanish["statusAll"],
        json!("Todos (Estado)"),
        "the reset option substitutes the live header too: {spanish}"
    );
    // Identity did not move with the copy.
    assert_eq!(spanish["clientId"], english["clientId"], "{spanish}");
    assert_eq!(spanish["statusId"], english["statusId"], "{spanish}");
    assert_eq!(
        spanish["statusValue"],
        json!("Urgent"),
        "the value typed before the swap is still the control's value: {spanish}"
    );
    assert_eq!(
        spanish["rows"],
        json!(1),
        "and still filters the rows -- the value signal was kept, not rebuilt: {spanish}"
    );

    // And back: the copy follows the signal in both directions.
    click(
        &harness,
        "#entity-table-filter-row-fixture [data-testid='entity-filter-row-toggle-language']",
    )
    .await;
    let back = filter_row_copy(&harness).await;
    assert_eq!(back["clientLabel"], json!("Filter Client"), "{back}");
    assert_eq!(back["statusAll"], json!("All (Status)"), "{back}");
    assert_eq!(back["rows"], json!(1), "{back}");

    assert_no_browser_errors(&harness, "EntityAutoFilters live column header").await;
}

/// The debounced cell's observable state on the filter-row fixture.
async fn debounced_cell_state(harness: &pixelproof_web::Harness) -> Value {
    eval_json(
        harness,
        r#"(() => {
            const root = document.querySelector('#entity-table-filter-row-fixture');
            const client = root.querySelector('[data-entity-filter-control="client"]');
            return {
                kind: client.dataset.entityFilterKind,
                apply: client.dataset.entityFilterApply,
                debounceMs: client.dataset.entityFilterDebounceMs,
                pending: client.dataset.entityFilterPending ?? null,
                ariaBusy: client.getAttribute('aria-busy'),
                value: client.value,
                commits: root.querySelector('[data-testid="entity-filter-row-commit-count"]').textContent.trim(),
                committed: root.querySelector('[data-testid="entity-filter-row-committed"]').textContent.trim(),
                rows: root.querySelectorAll('tbody tr[data-entity-row-key]').length,
                // The column headers' sort controls are buttons and belong
                // there; the ruling forbids buttons in the FILTER row.
                theadButtons: root.querySelectorAll(
                    'thead tr:has([data-entity-filter-placement="header"]) button'
                ).length,
            };
        })()"#,
    )
    .await
}

/// Types `values` into the debounced client cell as consecutive input
/// events, the way a keystroke burst reaches the component.
async fn type_into_debounced_cell(harness: &pixelproof_web::Harness, values: &[&str]) {
    let expression = format!(
        r#"(() => {{
            const client = document.querySelector('#entity-table-filter-row-fixture [data-entity-filter-control="client"]');
            for (const value of {values}) {{
                client.value = value;
                client.dispatchEvent(new Event('input', {{ bubbles: true }}));
            }}
            return client.value;
        }})()"#,
        values = json!(values)
    );
    let last = values.last().copied().unwrap_or_default();
    assert_eq!(eval_json(harness, &expression).await, json!(last));
}

/// ldui-ga96: a `filterable_text_debounced(500)` column applies ONCE after
/// the quiet window (three keystrokes inside it are one proposal), reports
/// itself pending meanwhile, applies IMMEDIATELY on Enter (cancelling the
/// pending timer), and never grows an Apply button in the `thead` -- the
/// owner ruling that sent Office's Clients search back here.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn debounced_text_filter_applies_after_quiet_or_enter_and_never_renders_apply() {
    let harness = harness_at("/components/entity-table-filter-row").await;
    begin_browser_error_capture(&harness).await;
    wait_for_selector(
        &harness,
        "#entity-table-filter-row-fixture [data-entity-filter-control='client']",
    )
    .await;

    let rest = debounced_cell_state(&harness).await;
    assert_eq!(rest["kind"], json!("text"), "it IS a text filter: {rest}");
    assert_eq!(rest["apply"], json!("debounced"), "{rest}");
    assert_eq!(rest["debounceMs"], json!("500"), "{rest}");
    assert_eq!(
        rest["pending"],
        Value::Null,
        "nothing pending at rest: {rest}"
    );
    assert_eq!(rest["ariaBusy"], Value::Null, "{rest}");
    assert_eq!(rest["commits"], json!("0"), "{rest}");
    assert_eq!(rest["rows"], json!(3), "{rest}");
    assert_eq!(
        rest["theadButtons"],
        json!(0),
        "the filter row holds only cells that apply as typed -- no Apply button: {rest}"
    );

    // Three keystrokes inside one quiet window.
    type_into_debounced_cell(&harness, &["C", "Cl", "Client 1"]).await;
    let typing = debounced_cell_state(&harness).await;
    assert_eq!(
        typing["value"],
        json!("Client 1"),
        "the cell shows what is being typed, not the accepted value: {typing}"
    );
    assert_eq!(
        typing["pending"],
        json!("true"),
        "the pending hook is up between keystrokes: {typing}"
    );
    assert_eq!(typing["ariaBusy"], json!("true"), "{typing}");
    assert_eq!(
        typing["commits"],
        json!("0"),
        "nothing applied per keystroke: {typing}"
    );
    assert_eq!(typing["rows"], json!(3), "{typing}");

    tokio::time::sleep(Duration::from_millis(1_200)).await;
    let applied = debounced_cell_state(&harness).await;
    assert_eq!(
        applied["commits"],
        json!("1"),
        "three keystrokes in one window are ONE proposal: {applied}"
    );
    assert_eq!(applied["committed"], json!("Client 1"), "{applied}");
    assert_eq!(applied["pending"], Value::Null, "{applied}");
    assert_eq!(applied["ariaBusy"], Value::Null, "{applied}");
    assert_eq!(applied["value"], json!("Client 1"), "{applied}");
    assert_eq!(
        applied["rows"],
        json!(1),
        "the local predicate runs on the committed value: {applied}"
    );

    // A new keystroke, then Enter before the window elapses: Enter commits
    // NOW and the timer it cancelled never fires a second proposal.
    type_into_debounced_cell(&harness, &["Client"]).await;
    let pending_again = debounced_cell_state(&harness).await;
    assert_eq!(pending_again["pending"], json!("true"), "{pending_again}");
    assert_eq!(pending_again["commits"], json!("1"), "{pending_again}");
    assert_eq!(
        eval_json(
            &harness,
            r#"(() => {
                const client = document.querySelector('#entity-table-filter-row-fixture [data-entity-filter-control="client"]');
                client.focus();
                return client.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }));
            })()"#,
        )
        .await,
        json!(false),
        "Enter is consumed by the cell (default prevented)"
    );
    let entered = debounced_cell_state(&harness).await;
    assert_eq!(
        entered["commits"],
        json!("2"),
        "Enter applies immediately, well inside the 500 ms window: {entered}"
    );
    assert_eq!(entered["committed"], json!("Client"), "{entered}");
    assert_eq!(entered["pending"], Value::Null, "{entered}");
    assert_eq!(entered["ariaBusy"], Value::Null, "{entered}");
    assert_eq!(entered["rows"], json!(3), "{entered}");

    tokio::time::sleep(Duration::from_millis(1_200)).await;
    let settled = debounced_cell_state(&harness).await;
    assert_eq!(
        settled["commits"],
        json!("2"),
        "the cancelled timer must not fire a duplicate proposal: {settled}"
    );
    assert_eq!(settled["theadButtons"], json!(0), "{settled}");

    assert_no_browser_errors(&harness, "EntityTable debounced text filter").await;
}

/// ldui-q7yl (4iiz-Office production): selecting a primary/secondary cell and
/// copying it must give the VISIBLE text once. The cell keeps an `sr-only`
/// accessible copy beside its aria-hidden visible lines, and a selection used
/// to take both ("Andrea Loesa\nAndrea Loesa"). Negative control: making that
/// copy selectable again must bring the duplicate back, or this test cannot
/// see the defect.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires demo dev server (cargo xtask test-client-snapshot)"]
async fn copying_a_primary_secondary_cell_copies_the_visible_text_once() {
    let harness = harness_at("/components/entity-table-presentation").await;
    wait_for_selector(
        &harness,
        "#entity-table-presentation-fixture td[data-entity-column='contact'] [data-entity-semantic-cell='primary-secondary']",
    )
    .await;
    begin_browser_error_capture(&harness).await;

    const SELECT: &str = r##"(() => {
        const cell = document.querySelector(
            "#entity-table-presentation-fixture [data-entity-row-key='presentation-1'] td[data-entity-column='contact']"
        );
        const wrapper = cell.querySelector('[data-entity-semantic-cell="primary-secondary"]');
        const primary = wrapper.querySelector('[data-entity-primary-secondary-line="primary"]').textContent.trim();
        const range = document.createRange();
        range.selectNodeContents(cell);
        const selection = window.getSelection();
        selection.removeAllRanges();
        selection.addRange(range);
        const copied = selection.toString();
        selection.removeAllRanges();
        const visible = wrapper.querySelector(':scope > [aria-hidden="true"]').innerText;
        return {
            primary,
            copied,
            visible,
            occurrences: copied.split(primary).length - 1,
        };
    })()"##;

    let copy = eval_json(&harness, SELECT).await;
    assert!(
        !copy["primary"].as_str().unwrap_or_default().is_empty(),
        "{copy}"
    );
    assert_eq!(
        copy["occurrences"],
        json!(1),
        "the name must be copied once: {copy}"
    );
    assert_eq!(
        copy["copied"].as_str().map(str::trim),
        copy["visible"].as_str().map(str::trim),
        "the copied text is the visible text: {copy}"
    );

    // Negative control: a selectable accessible copy duplicates the name.
    eval_json(
        &harness,
        r#"(() => {
            document.querySelectorAll('#entity-table-presentation-fixture [data-entity-accessible-text]')
                .forEach(el => { el.style.userSelect = 'text'; });
            return true;
        })()"#,
    )
    .await;
    let duplicated = eval_json(&harness, SELECT).await;
    assert!(
        duplicated["occurrences"].as_i64().unwrap_or(0) >= 2,
        "negative control: a selectable sr-only copy must duplicate the name, \
         or this test cannot see the defect: {duplicated}"
    );
    eval_json(
        &harness,
        r#"(() => {
            document.querySelectorAll('#entity-table-presentation-fixture [data-entity-accessible-text]')
                .forEach(el => { el.style.userSelect = ''; });
            return true;
        })()"#,
    )
    .await;

    assert_no_browser_errors(&harness, "primary/secondary cell copy").await;
}
