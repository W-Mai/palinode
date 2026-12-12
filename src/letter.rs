//! The ghost positions are ordered by their original place in the sentence.
//! They travel with edits, including multiple backspaces at the same boundary.
use mirui::prelude::*;
use mirui::ui::widgets::{TextDocument, TextSelection};
use unicode_segmentation::UnicodeSegmentation;

pub const SEED: &str = "我不想你";
pub const LIMIT: usize = 12;
pub const CX: f32 = 540.;
pub const CY: f32 = 264.;
pub const EYES: [(f32, f32); LIMIT] = [
    (-174., -58.),
    (174., -58.),
    (-109., 95.),
    (109., 95.),
    (-279., -137.),
    (279., -137.),
    (-90., -36.),
    (90., -36.),
    (-176., 52.),
    (176., 52.),
    (-77., 22.),
    (77., 22.),
];

#[derive(Clone, Debug)]
pub struct Word {
    pub slot: usize,
    pub text: String,
    pub at: u32,
    pos: usize,
    order: u32,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gesture {
    Eat,
    Give,
    Sing,
    Touch,
    Free,
}
#[derive(Clone)]
pub struct Flash {
    pub what: Gesture,
    pub at: u32,
    pub slot: usize,
    pub text: String,
}
#[derive(Default)]
pub struct Life {
    pub now: u32,
    pub words: Vec<Word>,
    pub flashes: Vec<Flash>,
    pub page: String,
    pub verse: u32,
    pub gene: u32,
    pub muted: bool,
    pub confirm: u32,
    pub released: Option<u32>,
    pub busy: bool,
    pub full: u32,
    pub touched: bool,
    pub current: Option<usize>,
    drag: Option<usize>,
    score: Vec<(u32, usize)>,
    selection: Option<TextSelection>,
    sound: Option<Note>,
    tick: u32,
}
impl Life {
    pub fn word(&self, slot: usize) -> Option<&Word> {
        self.words.iter().find(|w| w.slot == slot)
    }
    pub fn newest(&self) -> Option<&Word> {
        self.words.iter().max_by_key(|w| w.order)
    }
    pub fn age(&self) -> f32 {
        self.released
            .map(|t| (self.now - t) as f32 / 1000.)
            .unwrap_or(10.)
    }
    pub fn count(&self) -> usize {
        self.words
            .iter()
            .map(|w| w.text.graphemes(true).count())
            .sum()
    }
    fn stop(&mut self) {
        self.score.clear();
        self.busy = false;
        self.confirm = 0;
        self.current = None;
    }
    fn emit(&mut self, what: Gesture, slot: usize, text: String) {
        let hash = text
            .chars()
            .fold(19u32, |s, c| s.wrapping_mul(131).wrapping_add(c as u32));
        self.sound = Some(Note::Play(what, hash));
        if self.flashes.len() >= 24 {
            self.flashes.remove(0);
        }
        self.flashes.push(Flash {
            what,
            at: self.now,
            slot,
            text,
        });
    }
    fn change(&mut self, next: String, cursor: Option<usize>) {
        if self.page == next {
            return;
        }
        self.stop();
        self.touched = true;
        let (a, b, end) = delta(&self.page, &next, cursor);
        let lost = &self.page[a..b];
        let gap = self.words.partition_point(|w| w.pos <= a);
        for w in self.words.iter_mut().skip(gap) {
            w.pos = end + w.pos.saturating_sub(b);
        }
        if !lost.is_empty() {
            self.tick += 1;
            let slot = (0..LIMIT)
                .find(|&i| self.word(i).is_none())
                .unwrap_or_else(|| self.words.iter().min_by_key(|w| w.order).unwrap().slot);
            let bit = lost.to_owned();
            self.words.insert(
                gap,
                Word {
                    slot,
                    text: bit.clone(),
                    at: self.now,
                    pos: a,
                    order: self.tick,
                },
            );
            if self.words.len() > LIMIT {
                let i = self
                    .words
                    .iter()
                    .position(|w| w.slot == slot && w.order != self.tick)
                    .unwrap();
                self.words.remove(i);
            }
            self.current = Some(slot);
            self.emit(Gesture::Eat, slot, bit);
        }
        self.page = next;
    }
    fn play(&mut self) {
        if self.busy {
            self.stop();
            return;
        }
        self.stop();
        let mut entries = self
            .words
            .iter()
            .map(|w| (w.order, w.at, w.slot))
            .collect::<Vec<_>>();
        entries.sort_unstable();
        let mut when = self.now;
        let mut prev: Option<u32> = None;
        for (_, at, slot) in entries.into_iter().rev() {
            if let Some(t) = prev {
                when += (t - at).clamp(360, 1350)
            }
            self.score.push((when, slot));
            prev = Some(at);
        }
        self.busy = !self.score.is_empty();
        if !self.busy {
            self.emit(Gesture::Touch, 0, String::new());
        }
    }
    fn advance(&mut self, dt: u32) {
        self.now += dt;
        self.flashes.retain(|f| self.now - f.at < 1650);
        if let Some((when, i)) = self.score.first().copied() {
            if self.now >= when {
                self.score.remove(0);
                self.current = Some(i);
                if let Some(w) = self.word(i) {
                    self.emit(Gesture::Sing, i, w.text.clone())
                }
            }
        } else if self.busy && self.flashes.last().is_none_or(|f| self.now - f.at > 1100) {
            self.busy = false;
        }
    }
}

// Use the actual caret to disambiguate identical neighbouring characters.
fn delta(before: &str, after: &str, cursor: Option<usize>) -> (usize, usize, usize) {
    let common = before
        .chars()
        .zip(after.chars())
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c.len_utf8())
        .sum::<usize>();
    let mut a = common;
    if let Some(c) =
        cursor.filter(|&v| v < common && after.is_char_boundary(v) && before.ends_with(&after[v..]))
    {
        a = c;
    }
    let tail = before[a..]
        .chars()
        .rev()
        .zip(after[a..].chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c.len_utf8())
        .sum::<usize>();
    (a, before.len() - tail, after.len() - tail)
}

pub enum Note {
    Play(Gesture, u32),
    Mute(bool),
}
#[model]
pub struct Letter {
    pub doc: model!(owned TextDocument),
    state: Life,
}
impl Default for Letter {
    fn default() -> Self {
        let mut doc = TextDocument::new();
        doc.set_capacity(384).unwrap();
        doc.set_text(SEED).unwrap();
        Self {
            doc: doc.into(),
            state: Life {
                page: SEED.into(),
                ..Life::default()
            },
        }
    }
}
#[model]
impl Letter {
    #[observe]
    pub fn frame(&self) -> u32 {
        self.state.now
    }
    #[observe]
    pub fn span(&self) -> i32 {
        let len = self
            .state
            .page
            .chars()
            .map(|c| if c.is_ascii() { 17 } else { 30 })
            .sum::<i32>();
        if len == 0 {
            238
        } else {
            (len + 32).clamp(82, 552)
        }
    }
    #[observe]
    pub fn path_text(&self) -> String {
        let mut marks = self.state.words.iter().collect::<Vec<_>>();
        marks.sort_by_key(|w| w.order);
        let text = marks
            .iter()
            .map(|w| w.text.as_str())
            .collect::<Vec<_>>()
            .join("  ·  ");
        let mut end = 0;
        for (i, bit) in text.grapheme_indices(true).take(40) {
            if i + bit.len() > 480 {
                break;
            }
            end = i + bit.len();
        }
        text[..end].to_owned()
    }
    pub fn inspect<R>(&self, f: impl FnOnce(&Life) -> R) -> R {
        f(&self.state)
    }
    pub fn changed(&mut self, cursor: Option<usize>) {
        let page = self.doc.read(str::to_owned);
        self.state.change(page, cursor);
    }
    #[effects]
    fn take_note(&mut self) -> Option<Note> {
        self.state.sound.take()
    }
    pub fn selection(&self) -> Option<TextSelection> {
        self.state.selection
    }
    pub fn step(&mut self, dt: u32) {
        self.state.selection = None;
        self.state.advance(dt);
    }
    pub fn move_caret(&mut self) {
        self.state.touched = true;
    }
    pub fn toggle(&mut self) {
        self.state.muted = !self.state.muted;
        self.state.sound = Some(Note::Mute(self.state.muted));
    }
    pub fn listen(&mut self) {
        self.state.play();
    }
    pub fn erase(&mut self, selection: TextSelection) {
        let mut range = selection.range();
        if range.is_empty() && range.start == 0 {
            range = self.state.page.len()..self.state.page.len();
        }
        if range.start == range.end {
            range.start = self.state.page[..range.start]
                .grapheme_indices(true)
                .next_back()
                .map(|x| x.0)
                .unwrap_or(0);
        }
        let start = range.start;
        if range.is_empty() {
            self.listen();
            return;
        }
        if self.doc.replace(range, "").is_ok() {
            self.changed(Some(start));
            self.state.selection = Some(TextSelection {
                anchor: start,
                cursor: start,
            });
        }
    }
    pub fn stroke(&mut self, slot: Option<usize>) {
        if self.state.drag == slot {
            return;
        }
        self.state.drag = slot;
        if let Some(i) = slot {
            self.touch(i, false);
        }
    }
    pub fn touch(&mut self, slot: usize, restore: bool) {
        let s = &mut self.state;
        s.stop();
        let Some(i) = s.words.iter().position(|w| w.slot == slot) else {
            s.emit(Gesture::Touch, slot, format!("{slot}"));
            return;
        };
        let b = &s.words[i];
        if !restore {
            s.current = Some(slot);
            s.emit(Gesture::Sing, slot, b.text.clone());
            return;
        }
        let end = b.pos + b.text.len();
        if self.doc.replace(b.pos..b.pos, &b.text).is_err() {
            s.full = s.now + 1800;
            return;
        }
        let bit = s.words.remove(i);
        for w in s.words.iter_mut().skip(i) {
            w.pos += bit.text.len();
        }
        s.selection = Some(TextSelection {
            anchor: end,
            cursor: end,
        });
        s.page = self.doc.read(str::to_owned);
        s.emit(Gesture::Give, slot, bit.text);
    }
    pub fn release(&mut self) {
        let s = &mut self.state;
        if s.confirm <= s.now {
            s.confirm = s.now + 3600;
            return;
        }
        // Only a pattern seed crosses the generation boundary.
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut ink = DefaultHasher::new();
        (s.gene, &s.page, s.verse).hash(&mut ink);
        for word in &s.words {
            (word.slot, &word.text).hash(&mut ink);
        }
        let old = s.gene;
        s.gene = (ink.finish() as u32).max(1);
        if s.gene % 4 == old % 4 || old == 0 && s.gene % 4 == 3 {
            s.gene = s.gene.wrapping_add(1).max(1);
        }
        s.stop();
        s.verse += 1;
        s.words.clear();
        s.flashes.clear();
        s.sound = None;
        s.released = Some(s.now);
        s.page.clear();
        s.touched = true;
        s.full = 0;
        s.selection = Some(TextSelection::default());
        self.doc.set_text("").unwrap();
        s.emit(Gesture::Free, 0, String::new());
    }
}
