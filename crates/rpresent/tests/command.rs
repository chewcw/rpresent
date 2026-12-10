// crates/rpresent/tests/command.rs
use std::str::FromStr;

use rpresent::command::{
    AnnotationCommand, AppCommand, AppCommandParseError, SpotlightCommand, ZoomCommand,
};

#[test]
fn routes_spot_strings_to_spotlight_commands() {
    assert_eq!(
        AppCommand::from_str("spot=on").unwrap(),
        AppCommand::Spotlight(SpotlightCommand::On)
    );
    assert_eq!(
        AppCommand::from_str("spot=off").unwrap(),
        AppCommand::Spotlight(SpotlightCommand::Off)
    );
    assert_eq!(
        AppCommand::from_str("spot=toggle").unwrap(),
        AppCommand::Spotlight(SpotlightCommand::Toggle)
    );
}

#[test]
fn routes_annotation_strings_to_annotation_commands() {
    assert_eq!(
        AppCommand::from_str("annotation=on").unwrap(),
        AppCommand::Annotation(AnnotationCommand::On)
    );
    assert_eq!(
        AppCommand::from_str("annotation=undo").unwrap(),
        AppCommand::Annotation(AnnotationCommand::Undo)
    );
}

#[test]
fn routes_zoom_strings_to_zoom_commands() {
    assert_eq!(
        AppCommand::from_str("zoom=on").unwrap(),
        AppCommand::Zoom(ZoomCommand::On)
    );
    assert_eq!(
        AppCommand::from_str("zoom=off").unwrap(),
        AppCommand::Zoom(ZoomCommand::Off)
    );
    assert_eq!(
        AppCommand::from_str("zoom=toggle").unwrap(),
        AppCommand::Zoom(ZoomCommand::Toggle)
    );
    assert_eq!(
        AppCommand::from_str("zoom=reset").unwrap(),
        AppCommand::Zoom(ZoomCommand::Reset)
    );
}

#[test]
fn unknown_prefix_is_reported_as_unknown_command() {
    let error = AppCommand::from_str("garbage").unwrap_err();
    assert_eq!(
        error,
        AppCommandParseError::UnknownCommand("garbage".to_owned())
    );

    let error = AppCommand::from_str("foo=bar").unwrap_err();
    assert_eq!(
        error,
        AppCommandParseError::UnknownCommand("foo=bar".to_owned())
    );
}

#[test]
fn invalid_value_after_known_prefix_propagates_downstream_error() {
    let error = AppCommand::from_str("annotation=width=lots").unwrap_err();
    assert!(
        matches!(error, AppCommandParseError::Annotation(_)),
        "expected a downstream annotation parse error"
    );
}
