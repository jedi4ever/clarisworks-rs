//! Zone roles (libmwaw `ClarisWksDocument::typeMainZones`): zone 1 and
//! every zone above it are the body chain; typed text zones (header,
//! footer, frame, footnote, table) pass their role to the zones directly
//! holding them; a drawing's master page is found by its zone type.

use crate::layout::zone_graph::{ZoneGraph, MAIN_ZONE};
use crate::{DocumentKind, FramePosition, Generation, TextFrame};
use std::collections::HashSet;

/// The role of a zone, propagated from typed text zones to their holders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Zone 1 and every zone above it.
    Main,
    Header,
    Footer,
    Frame,
    Footnote,
    Table,
    Master,
    Unknown,
}

impl ZoneGraph<'_> {
    pub(super) fn assign_roles(&mut self) {
        let mut todo = vec![MAIN_ZONE];
        let mut seen = HashSet::new();
        while let Some(id) = todo.pop() {
            if self.exists(id) && seen.insert(id) {
                self.roles.insert(id, Role::Main);
                todo.extend(self.fathers_of(id));
            }
        }
        for wanted in [
            Role::Header,
            Role::Footer,
            Role::Frame,
            Role::Footnote,
            Role::Table,
        ] {
            let typed: Vec<u16> = self
                .texts
                .iter()
                .filter(|(_, f)| text_role(f) == wanted)
                .map(|(&id, _)| id)
                .collect();
            for id in typed {
                for zone in std::iter::once(id).chain(self.fathers_of(id).collect::<Vec<_>>()) {
                    self.roles.entry(zone).or_insert(wanted);
                }
            }
        }
        self.master = self.find_master();
        if let Some(master) = self.master {
            self.roles.insert(master, Role::Master);
        }
    }

    /// A drawing's master page: the zone-1 object with zone type 0xa
    /// (generation 4 and later), when zone 1 is its only father.
    fn find_master(&self) -> Option<u16> {
        let old = matches!(
            self.doc.header.generation,
            Generation::ClarisWorks1 | Generation::ClarisWorks2To3
        );
        if self.doc.header.kind != DocumentKind::Drawing || old {
            return None;
        }
        let mut masters = self
            .groups
            .get(&MAIN_ZONE)?
            .objects
            .iter()
            .filter(|o| o.is_master_page());
        let id = masters.next()?.linked_zone()?;
        let only_father = self.fathers_of(id).eq([MAIN_ZONE]);
        (masters.next().is_none() && only_father && self.groups.contains_key(&id)).then_some(id)
    }
}

fn text_role(frame: &TextFrame) -> Role {
    match frame.position {
        FramePosition::Header => Role::Header,
        FramePosition::Footer => Role::Footer,
        FramePosition::Frame => Role::Frame,
        FramePosition::Footnote => Role::Footnote,
        FramePosition::Table => Role::Table,
        _ => Role::Unknown,
    }
}
