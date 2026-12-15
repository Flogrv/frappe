//! Sessions, lessons, and everything there is to type.

use std::collections::HashMap;

use frappe::keyboard::Layout;
use frappe::system::store::KeyStat;
use frappe::typing::material::{Material, SUBJECTS, Subject};
use frappe::typing::{Cell, Mark, Mode, Rng, Sample, Session, lesson};
use frappe::ui::practice::wrap;

fn layout(id: &str) -> &'static Layout {
    Layout::find(id).unwrap()
}

fn load(subject: &str, board: &str) -> Box<dyn Material> {
    Subject::find(subject).unwrap().load(layout(board))
}

fn session(mode: Mode, text: &str) -> Session {
    Session::new(mode, &text.split(' ').map(String::from).collect::<Vec<_>>())
}

/// Types text at a steady pace and returns the time of the last key.
fn type_all(session: &mut Session, text: &str, gap: f64) -> f64 {
    let mut now = 10.0;
    for (i, ch) in text.chars().enumerate() {
        now = 10.0 + i as f64 * gap;
        session.type_char(ch, now);
    }
    now
}

#[test]
fn modes_are_read_from_settings() {
    assert_eq!(Mode::parse("time 30"), Mode::Time(30));
    assert_eq!(Mode::parse("words 25"), Mode::Words(25));
    for text in ["lesson", "", "time", "time 0", "words 99999", "words x"] {
        assert_eq!(Mode::parse(text), Mode::Lesson, "{text}");
    }
}

#[test]
fn clean_run_scores_its_speed() {
    let text = "le chat dort sur la table";
    let mut run = session(Mode::Words(6), text);
    let end = type_all(&mut run, text, 0.2);
    assert!(run.finished());
    let outcome = run.outcome(end);
    // 25 keys over 24 gaps of 0.2 s.
    assert!((outcome.wpm - 62.5).abs() < 0.1, "{}", outcome.wpm);
    assert_eq!(outcome.accuracy, 100.0);
    assert!(outcome.consistency > 80.0);
    assert_eq!(outcome.wrong, 0);
}

#[test]
fn corrected_mistakes_still_cost_accuracy() {
    let mut run = session(Mode::Words(1), "abc");
    run.type_char('a', 1.0);
    run.type_char('x', 1.2);
    assert_eq!(run.cells[1].mark, Mark::Wrong);
    run.backspace(1.4);
    run.type_char('b', 1.6);
    run.type_char('c', 1.8);
    assert!(run.finished());
    let outcome = run.outcome(1.8);
    assert_eq!((outcome.right, outcome.wrong), (3, 1));
    assert_eq!(outcome.accuracy, 75.0);
    assert!(run.samples.contains(&Sample::Miss { ch: 'b' }));
    // The retyped b isn't a fair measure of speed.
    assert!(!run.samples.iter().any(|s| matches!(s, Sample::Hit { ch: 'b', .. })));
}

#[test]
fn space_gives_up_on_a_word_and_backspace_returns_to_it() {
    let mut run = session(Mode::Words(2), "maison verte");
    run.type_char(' ', 0.5);
    assert!(!run.running(), "a stray space is not a start");
    run.type_char('m', 1.0);
    run.type_char(' ', 1.2);
    assert_eq!(run.expected(), Some('v'));
    assert_eq!(run.cells[3].mark, Mark::Missed);
    run.type_char(' ', 1.3);
    assert_eq!(run.expected(), Some('v'), "a double space does nothing");
    run.backspace(1.4);
    run.backspace(1.5);
    assert_eq!(run.pos, 1);
}

#[test]
fn extra_letters_do_not_shift_the_words_after() {
    let mut run = session(Mode::Words(2), "le chat");
    for (i, ch) in "lee chat".chars().enumerate() {
        run.type_char(ch, 1.0 + i as f64 * 0.2);
    }
    assert!(run.finished());
    assert!(run.cells.iter().all(|cell| cell.mark == Mark::Right));
}

#[test]
fn a_lesson_waits_but_a_timed_test_does_not() {
    let mut lesson = session(Mode::Lesson, "ab");
    lesson.type_char('a', 10.0);
    assert!((lesson.elapsed(100.0) - 3.0).abs() < 1e-6);
    lesson.type_char('b', 100.0);
    assert!((lesson.elapsed(100.0) - 3.0).abs() < 1e-6);
    assert!(lesson.samples.is_empty(), "a long pause says nothing about a key");

    let mut test = session(Mode::Time(15), "abc def");
    test.type_char('a', 10.0);
    test.tick(24.9);
    assert!(!test.finished());
    test.type_char('b', 26.0);
    assert!(test.finished());
    assert_eq!(test.outcome(30.0).seconds, 15.0);
    assert_eq!(test.pos, 1, "a key after the end doesn't count");
}

#[test]
fn indentation_is_given_and_line_breaks_are_typed() {
    let words = ["\nif", "x:", "\n    go()"].map(String::from);
    let mut run = Session::new(Mode::Words(3), &words);
    let text: String = run.cells.iter().map(|cell| cell.ch).collect();
    assert_eq!(text, "if x:\n    go()");
    assert_eq!(run.words_done(), (0, 3));

    type_all(&mut run, "if x:", 0.2);
    run.type_char('g', 11.2);
    assert_eq!(run.expected(), Some('\n'), "a line break can't be skipped");
    run.type_char('\n', 11.4);
    assert_eq!(run.expected(), Some('g'), "the indentation is already there");
    run.backspace(11.6);
    assert_eq!(run.expected(), Some('\n'));
    for (i, ch) in "\ngo()".chars().enumerate() {
        run.type_char(ch, 12.0 + i as f64 * 0.2);
    }
    assert!(run.finished());
    assert_eq!(run.cells.iter().filter(|cell| cell.mark == Mark::Given).count(), 4);
    // Ten characters were typed; the four spaces earn nothing.
    assert!((run.wpm(12.8) - 10.0 / 5.0 / (2.8 / 60.0)).abs() < 0.1);
}

#[test]
fn giving_up_on_a_word_stops_at_the_line_break() {
    let words = ["\nreturn;", "\n}"].map(String::from);
    let mut run = Session::new(Mode::Words(2), &words);
    run.type_char('r', 1.0);
    run.type_char(' ', 1.2);
    assert_eq!(run.expected(), Some('\n'));
}

#[test]
fn lessons_use_only_open_characters() {
    for subject in SUBJECTS {
        for board in ["qwerty", "azerty", "bepo"] {
            let material = subject.load(layout(board));
            for open in lesson::START..=material.alphabet().len() {
                check_lessons(subject.id, &*material, open);
            }
        }
    }
}

fn check_lessons(id: &str, material: &dyn Material, open: usize) {
    let open = &material.alphabet()[..open];
    let focus = *open.last().unwrap();
    for seed in 0..4 {
        let words = material.lesson(open, Some(focus), &mut Rng::new(seed * 977 + 5));
        let length: usize = words.iter().map(|word| word.chars().count() + 1).sum();
        assert!(length >= 150, "{id} {focus}: {words:?}");
        let mut characters = words.iter().flat_map(|word| word.chars());
        assert!(characters.all(|ch| material.allows(open, ch)), "{id} {focus}: {words:?}");
        assert!(words.iter().any(|word| word.contains(focus)), "{id} {focus}: {words:?}");
    }
}

#[test]
fn characters_open_one_by_one_and_never_close() {
    let alphabet: Vec<char> = "abcdefghij".chars().collect();
    let good = KeyStat { hits: 50, misses: 0, ms: 200.0, slip: 0.0 };
    let slow = KeyStat { ms: 900.0, ..good };
    let mut stats: HashMap<char, KeyStat> = HashMap::new();
    assert_eq!(lesson::unlocked(&alphabet, &stats, 0, 35), lesson::START);
    for ch in "abcdef".chars() {
        stats.insert(ch, good);
    }
    assert_eq!(lesson::unlocked(&alphabet, &stats, 6, 35), 7);
    assert_eq!(lesson::focus(&alphabet[..7], &stats, 35), Some('g'));
    stats.insert('b', slow);
    assert_eq!(lesson::unlocked(&alphabet, &stats, 7, 35), 7);
    stats.insert('g', good);
    assert_eq!(lesson::focus(&alphabet[..7], &stats, 35), Some('b'));
    // Fast but careless isn't mastered.
    assert!(!lesson::mastered(Some(&KeyStat { slip: 0.4, ..good }), 35));
}

#[test]
fn everything_can_be_typed_on_every_layout() {
    for subject in SUBJECTS {
        for layout in Layout::all() {
            let material = subject.load(layout);
            assert!(material.alphabet().len() >= 20, "{} on {}", subject.id, layout.id);
            let words = material.test(600, true, &mut Rng::new(3));
            for ch in words.iter().flat_map(|word| word.chars()).filter(|ch| *ch != '\n') {
                assert!(layout.can_type(ch), "{} on {}: {ch}", subject.id, layout.id);
            }
        }
    }
}

#[test]
fn words_come_with_their_accents_on_their_own_keyboard() {
    let pairs = [
        ("fr", "azerty"),
        ("es", "qwerty-es"),
        ("de", "qwertz"),
        ("it", "qwerty-it"),
        ("pt", "qwerty-pt"),
    ];
    for (subject, board) in pairs {
        let missing = |list: &str| -> Vec<String> {
            let typable = |word: &str| word.chars().all(|ch| layout(board).can_type(ch));
            list.split_whitespace().filter(|word| !typable(word)).map(String::from).collect()
        };
        let path =
            format!("{}/src/typing/material/words/{subject}.txt", env!("CARGO_MANIFEST_DIR"));
        assert!(missing(&std::fs::read_to_string(path).unwrap()).is_empty(), "{subject}");
    }
}

#[test]
fn punctuation_is_up_to_you() {
    for (subject, board) in [("fr", "azerty"), ("en", "qwerty")] {
        let material = load(subject, board);
        let words = material.test(400, true, &mut Rng::new(3));
        assert_eq!(words.len(), 400);
        assert!(words.last().unwrap().ends_with('.'));
        assert!(words.iter().any(|word| word.contains('\'')));
        let plain = material.test(400, false, &mut Rng::new(3));
        assert!(plain.iter().flat_map(|word| word.chars()).all(|ch| ch.is_lowercase()));
    }
}

#[test]
fn code_comes_in_whole_lines() {
    let material = load("rust", "qwerty");
    for seed in 0..20 {
        let words = material.test(25, false, &mut Rng::new(seed * 31 + 1));
        assert!(words[0].starts_with('\n'));
        assert!((25..40).contains(&words.len()), "{}", words.len());
    }
}

fn lines(cells: &[Cell], columns: usize) -> Vec<String> {
    let text = |line: std::ops::Range<usize>| cells[line].iter().map(|cell| cell.ch).collect();
    wrap(cells, columns).into_iter().map(text).collect()
}

#[test]
fn lines_break_between_words() {
    let run = session(Mode::Words(5), "un deux trois quatre extraordinairement");
    assert_eq!(lines(&run.cells, 10), ["un deux ", "trois ", "quatre ", "extraordinairement"]);

    let code = ["\nfn", "main()", "{", "\n    let", "x;", "\n}"].map(String::from);
    let run = Session::new(Mode::Words(6), &code);
    assert_eq!(lines(&run.cells, 40), ["fn main() {\n", "    let x;\n", "}"]);
    assert_eq!(lines(&run.cells, 9), ["fn main() ", "{\n", "    let ", "x;\n", "}"]);
}

#[test]
fn survival_ends_at_three_errors_even_when_corrected() {
    assert_eq!(Mode::parse("survival"), Mode::Survival);
    let mut run = session(Mode::Survival, "one more word");
    type_all(&mut run, "onxey z", 0.15);
    assert!(run.lost() && run.finished());
    assert_eq!(run.words_done(), (1, 3));
    assert_eq!(run.peak_combo, 2);
    assert_eq!(run.combo, 0);
    assert_eq!(run.outcome(100.0).wrong, 3);
    run.retry();
    assert_eq!(run.lives(), 3);
    assert_eq!(run.peak_combo, 0);
    type_all(&mut run, "one more word", 0.15);
    assert!(run.finished() && !run.lost());
}

#[test]
fn strict_typing_blocks_skips_and_counts_corrected_errors() {
    let mut run = session(Mode::Words(2), "a cat");
    run.strict = true;
    type_all(&mut run, "a  c xat", 0.2);
    assert!(run.finished());
    assert_eq!(run.outcome(50.0).wrong, 2);
    assert_eq!(run.accuracy(), run.outcome(50.0).accuracy);
    assert_eq!(run.combo, 2);
    assert_eq!(run.peak_combo, 3);
}

#[test]
fn retry_preserves_code_indentation_but_resets_the_clock_and_errors() {
    let mut run = Session::new(Mode::Daily, &["if".into(), "\n  foo".into()]);
    type_all(&mut run, "i xf\nfoo", 0.2);
    assert!(run.finished());
    assert_eq!(run.outcome(30.0).wrong, 2);
    run.retry();
    assert_eq!(run.pos, 0);
    assert!(run.samples.is_empty() && !run.running());
    assert_eq!(run.accuracy(), 100.0);
    type_all(&mut run, "if\nfoo", 0.2);
    assert!(run.finished());
    assert_eq!(run.outcome(100.0).right, 6);
}
