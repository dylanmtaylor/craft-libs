//! A Photo Filter layer's Density field in Properties: it runs 1 to 100 while the dialog's runs 0 to 100, a value typed
//! out of range or with a fraction is held to the range, rounded and reported for the range alert, typed text keeps its
//! leading number with a leading `+` as its sign, and Shift+Up/Down add ten to the value as it is
//! (storytold/photocraft#25845).

use std::cell::RefCell;
use std::rc::Rc;

use craft_imaging::ui::adjust::{AdjustContext, PhotoFilter, PhotoFilterEditor};
use craft_ui::contract::{Bind, Role};
use craft_ui::testing::{Fixture, Target, trial};
use craft_ui::text::RangeAlert;
use egui::{Key, Modifiers, vec2};

struct Shown {
    value: PhotoFilter,
    alerts: Vec<RangeAlert>,
}

/// The editor over a filter of `density`: the Properties panel's, or the dialog's with `dialog`.
fn photo_filter(density: f64, dialog: bool) -> (Fixture, Rc<RefCell<Shown>>) {
    let mut value = PhotoFilter::default();
    value.density = density;
    let shown = Rc::new(RefCell::new(Shown { value, alerts: Vec::new() }));
    let held = Rc::clone(&shown);
    let mut fixture = Fixture::new(move |ui| {
        let context = if dialog { AdjustContext::dialog(true) } else { AdjustContext::properties(true) };
        let mut held = held.borrow_mut();
        let mut value = held.value;
        let out = PhotoFilterEditor::new("Photo Filter adjustment", Bind::bound(&mut value)).context(context).show(ui);
        held.value = value;
        held.alerts.extend(out.out_of_range);
    });
    fixture.room(vec2(420.0, 320.0)).settle();
    (fixture, shown)
}

fn field(fixture: &Fixture) -> Target {
    fixture.by_role(Role::SPIN_BUTTON).into_iter().find(|part| fixture.tree().name_of(part.node) == Some("Density")).expect("the Density field")
}

fn type_and_enter(fixture: &mut Fixture, text: &str) {
    let field = field(fixture);
    fixture.click(&field).settle();
    fixture.key(Key::A, Modifiers::COMMAND).type_text(text).key(Key::Enter, Modifiers::NONE).settle();
}

fn density(shown: &Rc<RefCell<Shown>>) -> f64 {
    shown.borrow().value.density
}

/// The layer's Density takes nothing below 1; the dialog's still takes 0, with no alert.
#[trial]
fn the_layer_density_starts_at_one_and_the_dialog_keeps_zero() {
    let (mut fixture, shown) = photo_filter(25.0, false);
    type_and_enter(&mut fixture, "0");
    assert!(density(&shown) > 0.0, "the layer's Density holds a typed 0 inside its range");

    let (mut fixture, shown) = photo_filter(25.0, true);
    type_and_enter(&mut fixture, "0");
    assert_eq!(density(&shown), 0.0, "the dialog's Density takes 0");
    assert!(shown.borrow().alerts.is_empty(), "the dialog reports no alert");
}

/// Past either end or with a fraction: held to the range and rounded to a whole number, reported once as a whole-number
/// alert over the layer's range. A whole number in range, the ends included, is no alert.
#[trial]
fn a_density_typed_out_of_range_or_with_a_fraction_is_held_and_reported() {
    for (typed, kept) in [("150", 100.0), ("0", 1.0), ("-5", 1.0), ("12.5", 13.0), ("12,5", 13.0)] {
        let (mut fixture, shown) = photo_filter(25.0, false);
        type_and_enter(&mut fixture, typed);
        assert_eq!(density(&shown), kept, "{typed} commits the closest whole number in range");
        let alerts = &shown.borrow().alerts;
        assert_eq!(alerts.len(), 1, "{typed} is reported once");
        let alert = &alerts[0];
        assert!(alert.whole, "{typed}: the alert asks for a whole number");
        assert!(alert.range.contains(&1.0) && !alert.range.contains(&0.0) && alert.range.contains(&100.0), "{typed}: {alert:?}");
        assert_eq!(alert.kept, kept, "{typed}: the alert names the value kept");
    }
    for typed in ["1", "37", "100"] {
        let (mut fixture, shown) = photo_filter(25.0, false);
        type_and_enter(&mut fixture, typed);
        assert!(shown.borrow().alerts.is_empty(), "{typed} is no alert");
    }
}

/// "+9" is 9, not 9 more; "3abc" is 3; "abc" and "" keep the value, with no alert.
#[trial]
fn typed_density_reads_its_leading_number_and_a_plus_as_its_sign() {
    let (mut fixture, shown) = photo_filter(13.0, false);
    type_and_enter(&mut fixture, "+9");
    assert_eq!(density(&shown), 9.0, "a leading plus is the number's sign");
    type_and_enter(&mut fixture, "3abc");
    assert_eq!(density(&shown), 3.0, "text after the number is dropped");
    for text in ["abc", ""] {
        type_and_enter(&mut fixture, text);
        assert_eq!(density(&shown), 3.0, "{text:?} keeps the value");
    }
    assert!(shown.borrow().alerts.is_empty(), "none of these is an alert");
}

/// Up and Down change the value by 1 and Shift+Up and Shift+Down by exactly 10, stopping at 1 and 100.
#[trial]
fn density_arrows_step_one_and_shift_arrows_ten_from_the_value_as_it_is() {
    let (mut fixture, shown) = photo_filter(25.0, false);
    let target = field(&fixture);
    fixture.click(&target).settle();
    for (key, mods) in [(Key::ArrowUp, Modifiers::NONE), (Key::ArrowUp, Modifiers::NONE), (Key::ArrowUp, Modifiers::SHIFT)] {
        fixture.key(key, mods).settle();
    }
    assert_eq!(density(&shown), 37.0, "25, Up, Up, Shift+Up");

    let (mut fixture, shown) = photo_filter(5.0, false);
    let target = field(&fixture);
    fixture.click(&target).settle();
    fixture.key(Key::ArrowDown, Modifiers::SHIFT).settle();
    assert_eq!(density(&shown), 1.0, "Shift+Down stops at 1");

    let (mut fixture, shown) = photo_filter(95.0, false);
    let target = field(&fixture);
    fixture.click(&target).settle();
    fixture.key(Key::ArrowUp, Modifiers::SHIFT).settle();
    assert_eq!(density(&shown), 100.0, "Shift+Up stops at 100");
    assert!(shown.borrow().alerts.is_empty(), "a step is no alert");
}
