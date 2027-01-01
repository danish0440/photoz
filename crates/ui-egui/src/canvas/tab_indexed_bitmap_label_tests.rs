//! #17607: an Indexed document's tab reads "(Index)" and a Bitmap document's "(Bitmap)", with no
//! bit depth; the other colour modes keep "(RGB/8)" and so on.

use serde_json::json;

use crate::PhotozApp;

use super::tab_title_at;

fn app() -> Box<PhotozApp> {
    let mut app = PhotozApp::new(photoz_engine::Session::new(), crate::Services::default());
    app.run("file.new", json!({"width": 40, "height": 30, "name": "oracle"})).unwrap();
    app
}

/// The document tab's title; the tab's modified mark is not part of the text.
fn title(app: &PhotozApp) -> String {
    tab_title_at(app, 0, 100.0)
}

fn indexed(app: &mut PhotozApp) {
    app.run("image.mode.indexedColor", json!({"palette": "exact", "forced": "none", "dither": "none", "transparency": false})).unwrap();
}

#[test]
fn an_indexed_document_names_its_mode_without_a_bit_depth() {
    let mut app = app();
    assert_eq!(title(&app), "oracle @ 100% (RGB/8)");

    indexed(&mut app);
    assert_eq!(title(&app), "oracle @ 100% (Index)");
}

#[test]
fn a_bitmap_document_names_its_mode_without_a_bit_depth() {
    let mut app = app();
    app.run("image.mode.grayscale", json!({})).unwrap();
    app.run("image.mode.bitmap", json!({"method": "threshold"})).unwrap();

    assert_eq!(title(&app), "oracle @ 100% (Bitmap)");
}

/// The measured label is the mode alone; a tab that also shows the active layer keeps it in front.
/// New Layer is not available in Indexed Color (#17370), so the layer comes from the conversion: a
/// transparent document converted with Transparency on keeps one layer ("Index"), which has the
/// Background traits (#29076); an opacity below 1 makes it ordinary, and it is renamed here so the
/// layer name and the mode label can't be mistaken for each other.
#[test]
fn the_layer_name_stays_in_front_of_the_indexed_label() {
    let mut app = PhotozApp::new(photoz_engine::Session::new(), crate::Services::default());
    app.run("file.new", json!({"width": 40, "height": 30, "name": "oracle", "background": "transparent"})).unwrap();
    app.run("image.mode.indexedColor", json!({"palette": "adaptive", "forced": "none", "dither": "none", "transparency": true})).unwrap();
    let id = app.session.active().and_then(|d| d.active_layer).expect("the conversion leaves an active layer");
    // An opacity below 1 makes the Index layer an ordinary one.
    app.run("layer.setProps", json!({"layer": id.0, "opacity": 0.5})).unwrap();
    app.run("layer.renameLayer", json!({"layer": id.0, "name": "Ink"})).unwrap();

    assert_eq!(title(&app), "oracle @ 100% (Ink, Index)");
}

#[test]
fn the_other_colour_modes_keep_their_bit_depth() {
    let mut app = app();
    app.run("image.mode.grayscale", json!({})).unwrap();
    assert_eq!(title(&app), "oracle @ 100% (Gray/8)");

    app.run("image.mode.cmyk", json!({})).unwrap();
    assert_eq!(title(&app), "oracle @ 100% (CMYK/8)");

    app.run("image.mode.lab", json!({})).unwrap();
    assert_eq!(title(&app), "oracle @ 100% (Lab/8)");
}
