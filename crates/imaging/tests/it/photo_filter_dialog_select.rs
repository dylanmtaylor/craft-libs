//! Photo Filter's preset select in the dialog (photocraft#25856): it stays enabled while Color is selected, and
//! picking a preset there selects Filter and takes the preset's colour. The Properties panel keeps it greyed under
//! Color (photo_filter_radios).

use std::cell::RefCell;
use std::rc::Rc;

use craft_behavior::Mixed;
use craft_imaging::ui::adjust::{AdjustContext, PhotoFilter, PhotoFilterEditor, PhotoFilterPreset};
use craft_theme::Srgba;
use craft_ui::contract::{Bind, Role};
use craft_ui::testing::{Fixture, Target, trial};
use egui::vec2;

/// Cooling Filter (80) as measured in the reference application: `#006dff`.
fn measured_cooling_80() -> Srgba {
    Srgba::rgb(0.0, 109.0 / 255.0, 1.0)
}

fn green() -> Srgba {
    Srgba::rgb(0.0, 1.0, 0.0)
}

/// The editor in a dialog over `start`, with the host's value.
fn dialog(start: PhotoFilter) -> (Fixture, Rc<RefCell<PhotoFilter>>) {
    let host = Rc::new(RefCell::new(start));
    let held = Rc::clone(&host);
    let mut fixture = Fixture::new(move |ui| {
        let mut value = held.borrow_mut();
        let _ = PhotoFilterEditor::new("Photo Filter", Bind::bound(&mut *value)).context(AdjustContext::dialog(true)).show(ui);
    });
    fixture.room(vec2(400.0, 600.0));
    fixture.settle();
    (fixture, host)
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

fn select(fixture: &Fixture) -> Target {
    fixture.by_role(Role::COMBO_BOX).into_iter().next().expect("the preset select")
}

/// Opens the select and picks the entry named `name`.
fn pick(fixture: &mut Fixture, name: &str) {
    let target = select(fixture);
    fixture.click(&target).settle();
    let entry = [Role::LIST_BOX_OPTION, Role::MENU_ITEM_RADIO, Role::MENU_ITEM]
        .into_iter()
        .flat_map(|role| fixture.by_role(role))
        .find(|entry| fixture.tree().name_of(entry.node) == Some(name))
        .unwrap_or_else(|| panic!("the {name} entry"));
    fixture.click(&entry).settle();
}

/// With Color selected the dialog's select is enabled; picking Cooling Filter (80) selects Filter and sets its colour.
#[trial]
fn picking_a_preset_from_color_selects_filter_and_takes_its_colour() {
    let mut custom = PhotoFilter::default();
    custom.color = green();
    let (mut fixture, host) = dialog(custom);
    assert!(checked(&fixture, "Color"), "a custom colour opens on Color");
    assert!(!fixture.tree().is_disabled_key(select(&fixture).node), "the dialog's select stays enabled with Color selected");
    pick(&mut fixture, "Cooling Filter (80)");
    assert!(checked(&fixture, "Filter"), "picking a preset selects Filter");
    assert!(host.borrow().color.same_rgb8(measured_cooling_80()), "the colour is the preset's");
}

/// After a custom colour the select still shows the last preset; picking that same preset from Color brings its
/// colour back and selects Filter.
#[trial]
fn picking_the_shown_preset_after_a_custom_colour_brings_it_back() {
    let (mut fixture, host) = dialog(PhotoFilter::new(PhotoFilterPreset::Cooling80.color(), 25.0, true));
    assert!(checked(&fixture, "Filter"));
    // A colour of the user's own, as the host writes the picker's OK, selects Color.
    let swatch = fixture.by_label("Filter Color").expect("the Filter Color swatch");
    fixture.click(&swatch).settle();
    host.borrow_mut().color = green();
    fixture.settle();
    assert!(checked(&fixture, "Color"), "the picked colour selects Color");
    assert_eq!(fixture.tree().value_of(select(&fixture).node), Some("Cooling Filter (80)"), "the last preset still shows");
    pick(&mut fixture, "Cooling Filter (80)");
    assert!(checked(&fixture, "Filter"), "picking the shown preset selects Filter");
    assert!(host.borrow().color.same_rgb8(measured_cooling_80()), "and replaces the custom colour with the preset's");
}
