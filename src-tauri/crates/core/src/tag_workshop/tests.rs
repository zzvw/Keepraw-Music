use super::*;

fn values(pairs: &[(Field, &str)]) -> Values {
    pairs.iter().map(|(f, v)| (*f, (*v).to_owned())).collect()
}

#[test]
fn every_field_round_trips_through_its_name() {
    for field in Field::ALL {
        assert_eq!(Field::parse(field.as_str()), Some(field));
        // The serialized name is the journal's and the frontend's: the
        // two spellings must be the same string.
        assert_eq!(
            serde_json::to_string(&field).unwrap(),
            format!("\"{}\"", field.as_str())
        );
    }
    assert_eq!(Field::parse("rating"), None);
}

#[test]
fn numbers_lose_their_zeros_and_zero_is_none() {
    assert_eq!(normalize(Field::TrackNumber, " 03 "), "3");
    assert_eq!(normalize(Field::DiscNumber, "0"), "");
    assert_eq!(normalize(Field::Year, "1991"), "1991");
    // Not a number: kept, for `validate` to name.
    assert_eq!(normalize(Field::Year, "199x"), "199x");
}

#[test]
fn artists_split_on_the_library_separator_alone() {
    assert_eq!(
        normalize(Field::Artist, " Earth, Wind & Fire "),
        "Earth, Wind & Fire"
    );
    assert_eq!(normalize(Field::Artist, "A;  B ; ; C"), "A; B; C");
    // A bare `;` is part of a name, as the scanner reads it.
    assert_eq!(normalize(Field::Artist, "A;B"), "A;B");
    assert_eq!(normalize(Field::Genre, "Rock;Jazz ; "), "Rock; Jazz");
}

#[test]
fn genres_read_as_the_tag_writer_writes_them() {
    // Deduplicated on the canonical name, and split on `\` as well:
    // the preview shows what the file will hold.
    assert_eq!(normalize(Field::Genre, "Rock; rock"), "Rock");
    assert_eq!(
        normalize(Field::Genre, "Alternative\\Rock"),
        "Alternative; Rock"
    );
}

#[test]
fn identifiers_are_compared_in_lower_case() {
    assert_eq!(
        normalize(
            Field::MbArtistId,
            "5B11F4CE-A62D-471E-81FC-A69A8278C7DA;5b11f4ce-a62d-471e-81fc-a69a8278c7db"
        ),
        "5b11f4ce-a62d-471e-81fc-a69a8278c7da; 5b11f4ce-a62d-471e-81fc-a69a8278c7db"
    );
}

#[test]
fn validation_names_what_cannot_be_written() {
    assert_eq!(validate(Field::Year, "abc"), Some("not_a_number"));
    assert_eq!(validate(Field::Year, "12000"), Some("out_of_range"));
    assert_eq!(validate(Field::TrackNumber, "70000"), Some("out_of_range"));
    assert_eq!(validate(Field::TrackNumber, ""), None);
    assert_eq!(
        validate(Field::MbReleaseId, "not-an-id"),
        Some("not_an_identifier")
    );
    assert_eq!(
        validate(
            Field::MbAlbumArtistId,
            "5b11f4ce-a62d-471e-81fc-a69a8278c7da; nope"
        ),
        Some("not_an_identifier")
    );
    assert_eq!(
        validate(Field::MbReleaseId, "9DCE399D-3EC7-34A4-97D0-B4BAC54E5F08"),
        None
    );
    assert_eq!(validate(Field::Title, "anything at all"), None);
}

#[test]
fn a_diff_lists_only_what_would_change() {
    let current = values(&[
        (Field::Title, "Smells Like Teen Spirit"),
        (Field::TrackNumber, "01"),
        (Field::Genre, "Grunge"),
    ]);
    let wanted = values(&[
        // Same value, other spelling of the number: not a change.
        (Field::TrackNumber, "1"),
        // Same value with spaces around it: not a change.
        (Field::Title, " Smells Like Teen Spirit "),
        // A new field.
        (Field::Album, "Nevermind"),
        // A cleared one.
        (Field::Genre, ""),
    ]);
    assert_eq!(
        diff(&current, &wanted),
        vec![
            FieldDiff {
                field: Field::Album,
                old: String::new(),
                new: "Nevermind".into(),
            },
            FieldDiff {
                field: Field::Genre,
                old: "Grunge".into(),
                new: String::new(),
            },
        ]
    );
}

#[test]
fn a_field_left_out_of_a_change_is_left_alone() {
    let current = values(&[(Field::Title, "A"), (Field::Album, "B")]);
    assert!(diff(&current, &Values::new()).is_empty());
}
