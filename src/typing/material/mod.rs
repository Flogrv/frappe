//! What there is to type: the words of a language, or code.

mod code;
mod drill;
mod prose;

use crate::keyboard::Layout;
use crate::typing::Rng;

use code::Code;
use prose::Prose;

/// Something to practice on. Lessons stay within the open characters; tests
/// use everything.
///
/// Both return words to put a space between. A word that starts with a line
/// break begins a new line instead.
pub trait Material {
    /// The characters lessons teach, in order.
    fn alphabet(&self) -> &[char];
    /// Whether a lesson with these characters open may contain `ch`.
    fn allows(&self, open: &[char], ch: char) -> bool;
    fn is_code(&self) -> bool;
    fn lesson(&self, open: &[char], focus: Option<char>, rng: &mut Rng) -> Vec<String>;
    fn test(&self, count: usize, punctuation: bool, rng: &mut Rng) -> Vec<String>;
}

enum Source {
    /// Common words first, and the alphabet in the order it is taught.
    Words(&'static str, &'static str),
    /// Snippets with an empty line between them.
    Code(&'static str),
}

pub struct Subject {
    pub id: &'static str,
    pub name: &'static str,
    source: Source,
}

const fn words(
    id: &'static str,
    name: &'static str,
    list: &'static str,
    order: &'static str,
) -> Subject {
    Subject { id, name, source: Source::Words(list, order) }
}

const fn code(id: &'static str, name: &'static str, snippets: &'static str) -> Subject {
    Subject { id, name, source: Source::Code(snippets) }
}

/// Everything that can be typed. The first one is the fallback.
pub static SUBJECTS: &[Subject] = &[
    words("en", "English", include_str!("words/en.txt"), "etaoinshrdlucmfwygpbvkxqjz"),
    words("fr", "français", include_str!("words/fr.txt"), "esaitnrulodcmpévqfbghjàxèêyzçôûîâkwù"),
    words("es", "español", include_str!("words/es.txt"), "eaosrnidltcumpbgvyqéóíháfjzñúxk"),
    words("de", "Deutsch", include_str!("words/de.txt"), "enisratdhulcgmobwfkzüväßpjöyqx"),
    words("it", "italiano", include_str!("words/it.txt"), "eaionlrtscdupmvghfbzqàùòèéì"),
    words("pt", "português", include_str!("words/pt.txt"), "aeosrindmutclpvghqbfzjxãçéáóêíõúàâô"),
    code("c", "C", include_str!("code/c.txt")),
    code("cpp", "C++", include_str!("code/cpp.txt")),
    code("rust", "Rust", include_str!("code/rust.txt")),
    code("go", "Go", include_str!("code/go.txt")),
    code("python", "Python", include_str!("code/python.txt")),
    code("javascript", "JavaScript", include_str!("code/javascript.txt")),
    code("typescript", "TypeScript", include_str!("code/typescript.txt")),
    code("java", "Java", include_str!("code/java.txt")),
    code("bash", "Bash", include_str!("code/bash.txt")),
    code("sql", "SQL", include_str!("code/sql.txt")),
];

impl Subject {
    pub fn find(id: &str) -> Option<&'static Subject> {
        SUBJECTS.iter().find(|subject| subject.id == id)
    }

    pub fn load(&self, layout: &Layout) -> Box<dyn Material> {
        match self.source {
            Source::Words(list, order) => Box::new(Prose::new(list, order, layout)),
            Source::Code(snippets) => Box::new(Code::new(snippets)),
        }
    }
}
