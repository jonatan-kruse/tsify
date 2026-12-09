#![allow(dead_code)]

use indoc::indoc;
use pretty_assertions::assert_eq;
use tsify::Tsify;

#[test]
fn test_value_enum() {
    /// Comment for Color
    #[derive(Tsify)]
    #[tsify(value_enum)]
    enum Color {
        /// Comment for Red
        Red,
        /// Comment for DarkBlue
        DarkBlue,
        Green,
    }

    let expected = indoc! {r#"
        /**
         * Comment for Color
         */
        export enum Color {
            /**
             * Comment for Red
             */
            Red = "Red",
            /**
             * Comment for DarkBlue
             */
            DarkBlue = "DarkBlue",
            Green = "Green",
        }"#
    };

    assert_eq!(Color::DECL, expected);
}

#[test]
fn test_value_enum_members_keep_rust_names_and_take_serde_values() {
    #[derive(Tsify)]
    #[tsify(value_enum)]
    #[serde(rename_all = "snake_case")]
    enum Color {
        Red,
        DarkBlue,
        #[serde(rename = "forest-green")]
        Green,
    }

    let expected = indoc! {r#"
        export enum Color {
            Red = "red",
            DarkBlue = "dark_blue",
            Green = "forest-green",
        }"#
    };

    assert_eq!(Color::DECL, expected);
}

#[test]
fn test_value_enum_leaves_out_skipped_variants() {
    #[derive(Tsify)]
    #[tsify(value_enum)]
    enum Color {
        Red,
        #[serde(skip)]
        Hidden,
        #[serde(skip_serializing)]
        ReadOnly,
        #[serde(skip_deserializing)]
        WriteOnly(i32),
    }

    let expected = indoc! {r#"
        export enum Color {
            Red = "Red",
        }"#
    };

    assert_eq!(Color::DECL, expected);
}

#[test]
fn test_value_enum_with_raw_identifier() {
    #[derive(Tsify)]
    #[tsify(value_enum)]
    enum Keyword {
        r#Type,
        Plain,
    }

    let expected = indoc! {r#"
        export enum Keyword {
            Type = "Type",
            Plain = "Plain",
        }"#
    };

    assert_eq!(Keyword::DECL, expected);
}

#[test]
fn test_empty_value_enum() {
    #[derive(Tsify)]
    #[tsify(value_enum)]
    enum Empty {}

    assert_eq!(Empty::DECL, "export enum Empty {}");
}

#[test]
fn test_value_enum_with_rename() {
    #[derive(Tsify)]
    #[tsify(value_enum, rename = "Renamed")]
    enum Color {
        Red,
    }

    let expected = indoc! {r#"
        export enum Renamed {
            Red = "Red",
        }"#
    };

    assert_eq!(Color::DECL, expected);
}

#[test]
fn test_value_enum_with_affixes() {
    #[derive(Tsify)]
    #[tsify(value_enum, type_prefix = "Special", type_suffix = "Kind")]
    enum Color {
        Red,
    }

    let expected = indoc! {r#"
        export enum SpecialColorKind {
            Red = "Red",
        }"#
    };

    assert_eq!(Color::DECL, expected);
}
