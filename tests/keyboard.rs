//! Layouts and fingers.

use eframe::egui::Key;
use frappe::keyboard::{Finger, Layout, Press, accents};

fn find(id: &str) -> &'static Layout {
    Layout::find(id).unwrap()
}

fn at(row: usize, col: usize, shift: bool) -> Press {
    Press { row, col, shift, alt: false }
}

fn check_fingers(layout: &Layout, fingers: &[(&str, Finger)]) {
    for (letters, finger) in fingers {
        for ch in letters.chars() {
            assert_eq!(layout.finger(layout.locate(ch)[0]), *finger, "{} {ch}", layout.id);
        }
    }
}

#[test]
fn every_layout_types_every_character() {
    for layout in Layout::all() {
        for ch in ' '..='~' {
            assert!(layout.can_type(ch), "{}: {ch:?}", layout.id);
        }
        let sizes: Vec<usize> = layout.rows().iter().map(Vec::len).collect();
        assert!([[13, 12, 12, 11], [13, 13, 11, 10]].contains(&sizes[..].try_into().unwrap()));
    }
}

#[test]
fn what_is_located_is_what_is_typed() {
    for layout in Layout::all() {
        for ch in (' '..='~').chain("éèàùçêïñãßöü".chars()) {
            let typed: Vec<char> = layout
                .locate(ch)
                .iter()
                .filter_map(|step| layout.types((step.row, step.col), step.shift, step.alt))
                .collect();
            match typed[..] {
                [] => {}
                [only] => assert_eq!(only, ch, "{}", layout.id),
                [dead, next] => assert_eq!(accents::compose(dead, next), Some(ch), "{}", layout.id),
                _ => panic!("{}: {ch} takes too many keys", layout.id),
            }
        }
    }
}

#[test]
fn azerty_is_where_the_fingers_expect() {
    let azerty = find("azerty");
    assert_eq!(azerty.locate('é'), [at(0, 2, false)]);
    assert_eq!(azerty.locate('.'), [at(3, 8, true)]);
    assert_eq!(azerty.locate('ê'), [at(1, 10, false), at(1, 2, false)]);
    assert_eq!(azerty.locate('ï'), [at(1, 10, true), at(1, 7, false)]);
    assert_eq!(azerty.locate('{'), [Press { alt: true, ..at(0, 4, false) }]);
    assert!(azerty.locate('漢').is_empty());
    check_fingers(
        azerty,
        &[
            ("aqw&", Finger::LeftPinky),
            ("zsxé", Finger::LeftRing),
            ("edc\"", Finger::LeftMiddle),
            ("rtfgvb'(", Finger::LeftIndex),
            ("yuhjn,-è", Finger::RightIndex),
            ("ik;_", Finger::RightMiddle),
            ("ol:ç", Finger::RightRing),
            ("pmùà", Finger::RightPinky),
        ],
    );
}

#[test]
fn every_home_row_is_home() {
    let homes = [
        ("qwerty", "asdfjkl;"),
        ("qwerty-uk", "asdfjkl;"),
        ("azerty", "qsdfjklm"),
        ("qwertz", "asdfjklö"),
        ("qwerty-es", "asdfjklñ"),
        ("qwerty-it", "asdfjklò"),
        ("qwerty-pt", "asdfjklç"),
        ("dvorak", "aoeuhtns"),
        ("colemak", "arstneio"),
        ("bepo", "auietsrn"),
    ];
    for (id, home) in homes {
        let columns = [0, 1, 2, 3, 6, 7, 8, 9];
        for (ch, col) in home.chars().zip(columns) {
            assert_eq!(find(id).locate(ch), [at(2, col, false)], "{id} {ch}");
        }
    }
    let right = [("ujm7", Finger::RightIndex), ("ol.9", Finger::RightRing)];
    check_fingers(find("qwerty"), &right);
}

#[test]
fn physical_keys_are_found_by_place() {
    let (qwerty, azerty) = (find("qwerty"), find("azerty"));
    // The key labelled Q on a US board is A on this one.
    assert_eq!(azerty.spot(Key::Q), Some((1, 0)));
    assert_eq!(azerty.spot(Key::Semicolon), Some((2, 9)));
    assert_eq!(azerty.spot(Key::Z), Some((3, 1)));
    assert_eq!(qwerty.spot(Key::Z), Some((3, 0)));
    assert_eq!(azerty.spot(Key::IntlBackslash), Some((3, 0)));
    assert_eq!(qwerty.spot(Key::Backslash), Some((1, 12)));
}

#[test]
fn accents_come_apart_and_back_together() {
    for ch in "àéêñöçÀÉÊÑÖÇ^~`´¨".chars() {
        let (dead, next) = accents::split(ch).unwrap();
        assert!(accents::is_dead(dead));
        assert_eq!(accents::compose(dead, next), Some(ch));
    }
    assert_eq!(accents::split('e'), None);
}
