//! Photo Filter's captions in the dialog (storytold/photocraft#25855): no colons and "Preserve luminosity", while the
//! Properties panel keeps "Preserve Luminosity".

use craft_imaging::ui::adjust::{AdjustContext, PhotoFilter, PhotoFilterEditor};
use craft_ui::contract::Bind;
use craft_ui::testing::{Fixture, trial};

fn editor(context: AdjustContext) -> Fixture {
    let mut value = PhotoFilter::default();
    let mut fixture = Fixture::new(move |ui| {
        PhotoFilterEditor::new("Photo Filter", Bind::bound(&mut value)).context(context).show(ui);
    });
    fixture.settle();
    fixture
}

fn colons(fixture: &Fixture) -> usize {
    fixture.texts().iter().filter(|run| run.text.trim().ends_with(':')).count()
}

#[trial]
fn the_dialog_writes_its_captions_without_colons() {
    let fixture = editor(AdjustContext::dialog(true));
    assert_eq!(colons(&fixture), 0, "{:?}", fixture.texts().iter().map(|run| run.text.as_str()).collect::<Vec<_>>());
    for label in ["Filter", "Color", "Density"] {
        assert!(fixture.texts().iter().any(|run| run.text == label), "{label} is painted");
    }
}

#[trial]
fn the_dialog_checkbox_reads_in_sentence_case_and_the_panel_keeps_title_case() {
    let dialog = editor(AdjustContext::dialog(true));
    assert!(dialog.by_label("Preserve luminosity").is_some());
    assert!(dialog.by_label("Preserve Luminosity").is_none());
    let panel = editor(AdjustContext::properties(true));
    assert!(panel.by_label("Preserve Luminosity").is_some());
}
