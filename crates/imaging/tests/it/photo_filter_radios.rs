//! Photo Filter's Filter and Color radios (photocraft#25843): the swatch shows and picks the colour with either radio
//! selected, a picked colour selects Color, and Filter after a custom colour takes the colour of the preset the select
//! shows, which never lists a "Custom" entry.

use std::cell::RefCell;
use std::rc::Rc;

use craft_behavior::Mixed;
use craft_imaging::ui::adjust::{AdjustContext, PhotoFilter, PhotoFilterEditor, PhotoFilterPreset};
use craft_theme::Srgba;
use craft_ui::contract::{Bind, Role};
use craft_ui::testing::{Fixture, Target, trial};
use egui::vec2;

/// What the editor's host holds: the value and how many colour requests the swatch filed.
struct Host {
    value: PhotoFilter,
    asked: usize,
}

/// The editor in the Properties panel over `start`, with its host.
fn editor(start: PhotoFilter) -> (Fixture, Rc<RefCell<Host>>) {
    let host = Rc::new(RefCell::new(Host { value: start, asked: 0 }));
    let held = Rc::clone(&host);
    let mut fixture = Fixture::new(move |ui| {
        let mut host = held.borrow_mut();
        let out = PhotoFilterEditor::new("Photo Filter", Bind::bound(&mut host.value)).context(AdjustContext::properties(true)).show(ui);
        if out.pick_color.is_some() {
            host.asked += 1;
        }
    });
    fixture.room(vec2(400.0, 400.0));
    fixture.settle();
    (fixture, host)
}

fn preset_value(preset: PhotoFilterPreset) -> PhotoFilter {
    PhotoFilter::new(preset.color(), 25.0, true)
}

fn green() -> Srgba {
    Srgba::rgb(0.0, 1.0, 0.0)
}

fn radio(fixture: &Fixture, name: &str) -> Target {
    fixture
        .by_role(Role::RADIO_BUTTON)
        .into_iter()
        .find(|target| fixture.tree().name_of(target.node) == Some(name))
        .unwrap_or_else(|| panic!("the {name} radio"))
}

fn checked(fixture: &Fixture, name: &str) -> bool {
    fixture.tree().toggled_of(radio(fixture, name).node) == Some(Mixed::Same(true))
}

fn click_radio(fixture: &mut Fixture, name: &str) {
    let target = radio(fixture, name);
    fixture.click(&target).settle();
}

fn swatch(fixture: &Fixture) -> Target {
    fixture.by_label("Filter Color").expect("the Filter Color swatch")
}

fn select(fixture: &Fixture) -> Target {
    fixture.by_role(Role::COMBO_BOX).into_iter().next().expect("the preset select")
}

/// With Filter selected the swatch is enabled; its click asks for a colour, and an answer that changes the colour
/// selects Color.
#[trial]
fn the_swatch_picks_with_filter_selected_and_an_answer_selects_color() {
    let (mut fixture, host) = editor(PhotoFilter::default());
    assert!(checked(&fixture, "Filter"), "a preset colour opens on Filter");
    let target = swatch(&fixture);
    assert!(!fixture.tree().is_disabled_key(target.node), "the swatch is enabled with Filter selected");
    fixture.click(&target).settle();
    assert_eq!(host.borrow().asked, 1, "the click asks for a colour");
    // The host writes the picker's OK into the value.
    host.borrow_mut().value.color = green();
    fixture.settle();
    assert!(checked(&fixture, "Color"), "the picked colour selects Color");
    assert!(host.borrow().value.color.same_rgb8(green()), "the picked colour is kept");
}

/// Cancel leaves the colour as it was: Filter stays selected and nothing changes.
#[trial]
fn a_cancelled_pick_changes_nothing() {
    let (mut fixture, host) = editor(PhotoFilter::default());
    let target = swatch(&fixture);
    fixture.click(&target).settle();
    assert_eq!(host.borrow().asked, 1);
    fixture.settle();
    assert!(checked(&fixture, "Filter"), "Filter stays selected");
    assert_eq!(host.borrow().value, PhotoFilter::default(), "the value is unchanged");
    assert!(!fixture.tree().is_disabled_key(select(&fixture).node), "the select stays enabled");
}

/// Filter after a custom colour stores the colour of the preset the select shows; Color then keeps that colour.
#[trial]
fn filter_after_a_custom_colour_takes_the_shown_preset() {
    let mut custom = PhotoFilter::default();
    custom.color = green();
    let (mut fixture, host) = editor(custom);
    assert!(checked(&fixture, "Color"), "a custom colour opens on Color");
    let shown = select(&fixture);
    assert!(fixture.tree().is_disabled_key(shown.node), "the select is greyed while Color is selected");
    assert_eq!(fixture.tree().value_of(shown.node), Some("Warming Filter (85)"), "the select shows a preset, not Custom");
    click_radio(&mut fixture, "Filter");
    assert!(host.borrow().value.color.same_rgb8(PhotoFilterPreset::Warming85.color()), "Filter replaced the custom colour");
    click_radio(&mut fixture, "Color");
    assert!(host.borrow().value.color.same_rgb8(PhotoFilterPreset::Warming85.color()), "the custom colour is lost");
}

/// After a picked colour the select keeps showing, greyed, the preset it showed before, and Filter brings that
/// preset's colour back.
#[trial]
fn the_select_keeps_the_last_preset_through_a_custom_colour() {
    let (mut fixture, host) = editor(preset_value(PhotoFilterPreset::Cooling80));
    let target = swatch(&fixture);
    fixture.click(&target).settle();
    host.borrow_mut().value.color = green();
    fixture.settle();
    assert!(checked(&fixture, "Color"));
    let shown = select(&fixture);
    assert!(fixture.tree().is_disabled_key(shown.node), "the select is greyed while Color is selected");
    assert_eq!(fixture.tree().value_of(shown.node), Some("Cooling Filter (80)"), "the last preset still shows");
    click_radio(&mut fixture, "Filter");
    assert!(host.borrow().value.color.same_rgb8(PhotoFilterPreset::Cooling80.color()), "Filter takes the shown preset's colour");
}

/// The select lists exactly the 20 presets, with no "Custom" entry, also after a custom colour.
#[trial]
fn the_select_lists_only_the_presets() {
    let mut custom = PhotoFilter::default();
    custom.color = green();
    let (mut fixture, _) = editor(custom);
    click_radio(&mut fixture, "Filter");
    let target = select(&fixture);
    fixture.click(&target).settle();
    let names: Vec<String> = [Role::LIST_BOX_OPTION, Role::MENU_ITEM_RADIO, Role::MENU_ITEM]
        .into_iter()
        .flat_map(|role| fixture.by_role(role))
        .filter_map(|entry| fixture.tree().name_of(entry.node).map(str::to_owned))
        .collect();
    assert_eq!(names.len(), PhotoFilterPreset::ALL.len(), "one entry per preset: {names:?}");
    assert!(!names.iter().any(|name| name == "Custom"), "no Custom entry: {names:?}");
}
