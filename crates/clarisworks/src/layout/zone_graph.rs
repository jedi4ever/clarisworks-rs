//! The zone graph: which zone shows which (graphics objects link text,
//! groups and other zones; text tokens link inline graphics and
//! footnotes), its roots, and the role of every zone (body chain, header,
//! footer, frame, master page).
//! Facts: libmwaw `ClarisWksDocument::exploreZonesGraph`, `typeMainZones`,
//! `cleanZonesGraph`, `ClarisWksGraph::findMasterPage`; see ADR 0014.

pub use crate::layout::roles::Role;
use crate::{Document, GraphicsZone, ObjectKind, TextFrame, ZoneKind};
use std::collections::{BTreeMap, BTreeSet};

/// The body text and the main drawing layer are zone 1.
pub const MAIN_ZONE: u16 = 1;

/// Links between zones, built once per document.
pub struct ZoneGraph<'a> {
    pub doc: &'a Document,
    pub groups: BTreeMap<u16, &'a GraphicsZone>,
    pub texts: BTreeMap<u16, &'a TextFrame>,
    /// Zones of other kinds (spreadsheet, painting …) seen through links.
    others: BTreeMap<u16, ZoneKind>,
    fathers: BTreeMap<u16, BTreeSet<u16>>,
    pub(super) roles: BTreeMap<u16, Role>,
    /// Graphics zones sent page by page, in libmwaw's root order.
    pub roots: Vec<u16>,
    pub master: Option<u16>,
}

impl<'a> ZoneGraph<'a> {
    #[must_use]
    pub fn new(doc: &'a Document) -> ZoneGraph<'a> {
        let mut graph = ZoneGraph {
            doc,
            groups: BTreeMap::new(),
            texts: BTreeMap::new(),
            others: BTreeMap::new(),
            fathers: BTreeMap::new(),
            roles: BTreeMap::new(),
            roots: vec![],
            master: None,
        };
        for zone in &doc.graphics {
            graph.groups.entry(zone.zone_id).or_insert(zone);
        }
        for frame in &doc.text_frames {
            graph.texts.entry(frame.zone_id).or_insert(frame);
        }
        for object in doc.graphics.iter().flat_map(|zone| &zone.objects) {
            if let ObjectKind::Zone { zone_id, kind, .. } = object.kind {
                if kind != ZoneKind::Missing {
                    graph.others.entry(zone_id).or_insert(kind);
                }
            }
        }
        let edges: Vec<(u16, u16)> = graph.edges().collect();
        for (father, child) in edges {
            if father != child && graph.exists(child) {
                graph.fathers.entry(child).or_default().insert(father);
            }
        }
        graph.assign_roles();
        graph.roots = crate::layout::roots::find_roots(&graph);
        graph
    }

    /// (father, child) pairs: object links, then text tokens and section
    /// headers/footers.
    fn edges(&self) -> impl Iterator<Item = (u16, u16)> + '_ {
        let objects = self.groups.iter().flat_map(|(&id, zone)| {
            zone.objects
                .iter()
                .filter_map(move |o| Some((id, o.linked_zone()?)))
        });
        let tokens = self
            .texts
            .iter()
            .flat_map(|(&id, frame)| {
                let tokens = frame.tokens.iter().filter_map(crate::Token::linked_zone);
                let sections = frame.sections.iter().flat_map(|s| s.header_footer);
                tokens.chain(sections).map(move |child| (id, child))
            })
            .filter(|&(_, child)| child > 0);
        objects.chain(tokens)
    }

    /// Every zone id that exists, in id order.
    pub fn zone_ids(&self) -> BTreeSet<u16> {
        self.groups
            .keys()
            .chain(self.texts.keys())
            .chain(self.others.keys())
            .copied()
            .collect()
    }

    #[must_use]
    pub fn exists(&self, id: u16) -> bool {
        self.groups.contains_key(&id) || self.texts.contains_key(&id) || self.others.contains_key(&id)
    }

    pub fn fathers_of(&self, id: u16) -> impl Iterator<Item = u16> + '_ {
        self.fathers.get(&id).into_iter().flatten().copied()
    }

    /// Children in link order (object links, then text tokens).
    pub fn children_of(&self, id: u16) -> Vec<u16> {
        self.edges()
            .filter(|&(f, c)| f == id && c != id && self.exists(c))
            .map(|(_, c)| c)
            .collect()
    }

    #[must_use]
    pub fn role(&self, id: u16) -> Role {
        self.roles.get(&id).copied().unwrap_or(Role::Unknown)
    }

    #[must_use]
    pub fn is_header_footer(&self, id: u16) -> bool {
        matches!(self.role(id), Role::Header | Role::Footer)
    }

    /// The kind of zone `id`, if it exists.
    #[must_use]
    pub fn kind(&self, id: u16) -> Option<ZoneKind> {
        if self.groups.contains_key(&id) {
            Some(ZoneKind::Graphics)
        } else if self.texts.contains_key(&id) {
            Some(ZoneKind::Text)
        } else {
            self.others.get(&id).copied()
        }
    }
}
