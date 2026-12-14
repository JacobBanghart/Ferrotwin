//! The frame path of a generated model (docs/spikes/batched-crossings.md): what a store observing
//! frames is sent, read back here the way the Compose store reads it (TwinFrame.kt).

use std::sync::{Arc, Mutex};

use crossings::{CrossingsFrameObserver, CrossingsModel};

#[derive(Default)]
struct Frames(Mutex<Vec<Vec<u8>>>);

impl CrossingsFrameObserver for Frames {
    fn changed(&self, frame: Vec<u8>) {
        self.0.lock().unwrap().push(frame);
    }
}

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn take(&mut self, n: usize) -> &[u8] {
        let s = &self.b[self.at..self.at + n];
        self.at += n;
        s
    }
    fn u8(&mut self) -> u8 {
        self.take(1)[0]
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes(self.take(2).try_into().unwrap())
    }
    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.take(4).try_into().unwrap())
    }
    fn u64(&mut self) -> u64 {
        u64::from_le_bytes(self.take(8).try_into().unwrap())
    }
    fn string(&mut self) -> String {
        let n = self.u32() as usize;
        String::from_utf8(self.take(n).to_vec()).unwrap()
    }
}

// The ids: the fields the view uses, in the order the struct declares them, then the methods it
// shows (a number shown as Text is one too: Rust formats it, `expr_count`).
const TITLE: u16 = 0;
const ACTIVE: u16 = 11;
const DRAFT: u16 = 14;
const ROWS: u16 = 15;
const GREETING: u16 = 16;
const SUMMARY: u16 = 17;
const STATUS: u16 = 18;
const DRAFT_LENGTH: u16 = 19;
const EXPR_COUNT: u16 = 20;

/// The frame's seq, whether it's full, and its ids, skipping each value by its type.
fn ids(frame: &[u8]) -> (u64, bool, Vec<u16>) {
    let mut r = Reader { b: frame, at: 0 };
    let seq = r.u64();
    let full = r.u8() == 1;
    let mut ids = Vec::new();
    while r.at < frame.len() {
        let id = r.u16();
        ids.push(id);
        match id {
            0..=7 | 14 | 16..=21 => {
                r.string();
            }
            8..=10 => {
                if r.u8() == 1 {
                    r.string();
                }
            }
            11..=13 => {
                r.u8();
            }
            15 => {
                let (_reset, splices) = (r.u8(), r.u32());
                for _ in 0..splices * 3 {
                    r.u32();
                }
                for _ in 0..r.u32() {
                    r.string();
                    r.string();
                    r.string();
                    if r.u8() == 1 {
                        r.string();
                    }
                    r.u8();
                }
            }
            _ => panic!("no value {id}"),
        }
    }
    (seq, full, ids)
}

#[test]
fn a_store_is_made_from_one_frame_of_everything() {
    let model = CrossingsModel::new();
    let frame = model.observe_frames(Arc::new(Frames::default()));
    let (seq, full, ids) = ids(&frame);
    assert_eq!((seq, full), (0, true));
    assert_eq!(ids, (0..22).collect::<Vec<u16>>());
}

#[test]
fn each_change_is_one_frame_of_what_changed() {
    let model = CrossingsModel::new();
    let frames = Arc::new(Frames::default());
    model.observe_frames(frames.clone());

    model.bump_one();
    model.bump_eight();
    model.set_draft("hi".into());
    let sent = frames.0.lock().unwrap().clone();
    assert_eq!(sent.len(), 3);
    assert_eq!(ids(&sent[0]), (1, false, vec![TITLE]));
    // Eight fields, and the methods that read them.
    assert_eq!(ids(&sent[1]), (2, false, vec![TITLE, 1, 2, 3, 6, 8, ACTIVE, GREETING, STATUS, EXPR_COUNT]));
    assert_eq!(ids(&sent[2]), (3, false, vec![DRAFT, DRAFT_LENGTH]));
}

#[test]
fn a_change_the_view_doesnt_show_sends_nothing() {
    let model = CrossingsModel::new();
    let frames = Arc::new(Frames::default());
    model.observe_frames(frames.clone());
    model.nothing();
    assert!(frames.0.lock().unwrap().is_empty());
    // And the next frame follows on, with no gap for the store to fill.
    model.bump_one();
    assert_eq!(ids(&frames.0.lock().unwrap()[0]).0, 1);
}

#[test]
fn a_list_change_is_its_splices() {
    let model = CrossingsModel::new();
    let frames = Arc::new(Frames::default());
    model.observe_frames(frames.clone());
    model.rows_10();
    model.toggle(3);
    let sent = frames.0.lock().unwrap().clone();
    assert_eq!(ids(&sent[0]).2, vec![ROWS, SUMMARY]);
    // The toggle: one splice of one row at 3, and that row.
    let toggle = &sent[1];
    let mut r = Reader { b: toggle, at: 9 };
    assert_eq!(r.u16(), ROWS);
    assert_eq!((r.u8(), r.u32(), r.u32(), r.u32(), r.u32(), r.u32()), (0, 1, 3, 1, 1, 1));
    assert_eq!(r.string(), "row-000003");
    // A store made now starts from everything, numbered as the last change.
    let (seq, full, _) = ids(&model.frame_snapshot());
    assert_eq!((seq, full), (2, true));
}
