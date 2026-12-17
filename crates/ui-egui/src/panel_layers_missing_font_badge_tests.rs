//! #18326: a type layer whose font is not installed carries a warning badge on its thumbnail and a warning on its
//! Layers panel row; other layers carry neither. Replacing the font clears both and undo brings them back.

use craft::layers::ui::tree::{LayerTree, ThumbBadge};
use photoz_doc::LayerId;
use serde_json::json;

use crate::PhotozApp;
use crate::panels::layers_tree::PhotoLayers;

const MISSING: &str = "NoSuchFamily18326";

fn type_layer(app: &mut PhotozApp, font: Option<&str>) -> LayerId {
    let mut p = json!({"text": "Hi", "x": 2, "y": 12, "size": 10});
    if let Some(font) = font {
        p["font"] = json!(font);
    }
    app.run("type.create", p).unwrap();
    app.session.active().unwrap().active_layer().unwrap()
}

/// The warning the Layers panel shows on `id`'s row now.
fn warning(app: &PhotozApp, id: LayerId) -> Option<String> {
    PhotoLayers::new(app, app.session.active().unwrap(), &Default::default(), false, None).info(&id).warning
}

/// Whether `id`'s thumbnail carries the missing-font badge now.
fn badged(app: &PhotozApp, id: LayerId) -> bool {
    PhotoLayers::new(app, app.session.active().unwrap(), &Default::default(), false, None).info(&id).thumb_badge == Some(ThumbBadge::MissingFont)
}

#[test]
fn only_a_type_layer_with_a_missing_font_warns_until_the_font_is_replaced() {
    let mut app = PhotozApp::new(photoz_engine::Session::new(), crate::Services::default());
    app.run("file.new", json!({"width": 40, "height": 20})).unwrap();
    let pixels = app.session.active().unwrap().active_layer().unwrap();
    let installed = type_layer(&mut app, None);
    let missing = type_layer(&mut app, Some(MISSING));

    assert!(warning(&app, missing).is_some(), "the type layer with a missing font warns");
    assert_eq!(warning(&app, installed), None, "a type layer with an installed font does not");
    assert_eq!(warning(&app, pixels), None, "a pixel layer does not");
    assert!(badged(&app, missing), "the type layer with a missing font has the badge on its thumbnail");
    assert!(!badged(&app, installed) && !badged(&app, pixels), "the other layers have none");

    app.run("type.replaceAllMissingFonts", json!({})).unwrap();
    assert_eq!(warning(&app, missing), None, "the warning goes once the font is replaced");
    assert!(!badged(&app, missing), "and so does the badge");

    app.run("edit.undo", json!({})).unwrap();
    assert!(warning(&app, missing).is_some(), "undo brings the missing font and its warning back");
    assert!(badged(&app, missing), "and its badge");
}
