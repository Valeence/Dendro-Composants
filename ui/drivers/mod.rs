//! Deux vues de Composants, même panneau logique dans tous les formats de fenêtre.
mod bios;
mod overview;
use super::*;
use crate::drivers::{self as dr, Action as D, Confirm, Manager, Row, Section, WorkKind};
use A::Driver as Act;
const MINT: Ink = 0x70d7b4;
const BLUE: Ink = 0x9cc4ff;
const RULE: Ink = 0x262624;
const DARK: Ink = PC_BG;
const YELLOW: Ink = 0xf5c777;
const ROW_HEIGHT: i32 = 44;

fn value(v: &str) -> &str {
    if v.trim().is_empty() {
        "Non fournie"
    } else {
        v
    }
}
fn origin(o: &dr::Candidate) -> &'static str {
    if o.offer.package.is_some() {
        "ASUS"
    } else {
        "Windows Update"
    }
}

impl Panel {
    pub(super) fn components_bar(&mut self, s: &App) {
        let m = &s.drivers;
        let status = if m.writing() {
            "Opération en cours"
        } else if m.busy() {
            "Analyse en cours"
        } else if m.scan.reboot {
            "À redémarrer"
        } else {
            "Cet ordinateur"
        };
        if let Some(b) = m.bios.as_ref().filter(|b| m.visible && b.wizard.open) {
            let back = (b.wizard.work.is_none() && !m.busy())
                .then_some(Act(D::Bios(dr::bios::Action::Back)));
            self.module_bar(
                s,
                "DENDRO COMPOSANTS",
                &[("Pilotes", back, false), ("BIOS", None, true)],
                status,
            );
            return;
        }
        let inventory = (!m.writing()).then_some(Act(D::Open(false)));
        self.module_bar(
            s,
            "DENDRO COMPOSANTS",
            &[
                (
                    "Pilotes",
                    (!m.visible).then_some(Act(D::Open(true))),
                    m.visible,
                ),
                (
                    "Mon matériel",
                    if m.visible { inventory } else { None },
                    !m.visible,
                ),
            ],
            status,
        );
    }

    pub(super) fn pilots(&mut self, s: &App) {
        let m = &s.drivers;
        self.components_bar(s);
        if let Some(b) = m.bios.as_ref().filter(|b| b.wizard.open) {
            self.bios_page(s, b);
            return;
        }
        self.c.text([241, 54, 78, 40], "Pilotes", 211, SUB);
        self.c.text(
            [310, 54, 471, 40],
            if m.overview() {
                "Vue d’ensemble"
            } else {
                "Résultats et installation"
            },
            -16,
            WHITE,
        );
        let backup = [817, 57, 227, 34];
        let hot = !m.busy() && self.bind(backup, Act(D::Request(Confirm::Backup)));
        let ink = if m.busy() {
            FADE
        } else if hot {
            WHITE
        } else {
            SOFT
        };
        if hot {
            self.c.rect(backup, 6, CARD);
        }
        self.c.glyph([823, 57, 40, 34], '\u{e74e}', 16, ink);
        self.c
            .text([863, 57, 178, 34], "Sauvegarder les pilotes", -14, ink);
        if m.overview() {
            self.driver_overview(m);
            return;
        }
        self.driver_summary(m);
        let page_size = m.page_size();
        let offset = (dr::ROWS - page_size) as i32 * ROW_HEIGHT;
        let top = 238 + offset;
        for (x, w, label, section) in [
            (241, 143, "Mises à jour", Section::Offers),
            (391, 130, "Appareils", Section::Devices),
            (528, 123, "Fabricants", Section::Makers),
            (658, 119, "Historique", Section::History),
        ] {
            let b = [x, top, w, 36];
            let hot = self.bind(b, Act(D::Section(section)));
            let active = m.section == section;
            if hot {
                self.c.rect(b, 6, CARD);
            }
            self.c.mid(
                b,
                label,
                if active { -14 } else { 14 },
                if active || hot { WHITE } else { SUB },
            );
            if active {
                self.c.rect([x + w / 2 - 3, top + 36, 6, 6], 1, ACCENT);
            }
        }
        self.field(s, Field::Device, [790, top, 254, 36], "Filtrer…");
        if !m.query.is_empty() {
            self.icon([1010, top + 3, 29, 30], '\u{e711}', 12, Act(D::ClearSearch))
        } else if s.focus.is_none() {
            self.c.right([971, top, 62, 36], "Ctrl + F", 211, SUB)
        }
        self.c.rect([241, 286 + offset, 803, 1], 0, RULE);
        if m.rows.is_empty() {
            self.empty_driver_list(m, offset / 2)
        } else {
            for (index, &row) in m.rows.iter().skip(m.first).take(page_size).enumerate() {
                self.driver_line(m, row, 295 + offset + index as i32 * ROW_HEIGHT, index)
            }
        }
        if m.rows.len() > page_size {
            let n = m.rows.len();
            let track = 262 - offset;
            let h = (track * page_size as i32 / n as i32).max(16);
            self.c.rect(
                [
                    1036,
                    296 + offset + (track - h) * m.first as i32 / (n - page_size) as i32,
                    3,
                    h,
                ],
                1,
                0x626671,
            )
        }
        self.driver_detail(m);
    }

    fn empty_driver_list(&mut self, m: &Manager, dy: i32) {
        let unmatched = (
            '\u{e721}',
            "Aucun résultat",
            "Essaie un nom, une marque ou une version.",
            SUB,
        );
        let (icon, title, hint, tint) = if !m.query.is_empty() {
            unmatched
        } else if let Some(w) = m.work() {
            (
                '\u{e895}',
                w.label(),
                "Tu peux continuer à utiliser les autres onglets de Dendro App.",
                ACCENT,
            )
        } else {
            match m.section {
                // Hors filtrage, une recherche vide affiche la page d’accueil.
                Section::Offers => unmatched,
                Section::History => (
                    '\u{e81c}',
                    "Aucune opération enregistrée",
                    "Tes installations et tes sauvegardes apparaîtront ici.",
                    SUB,
                ),
                Section::Devices => (
                    '\u{e950}',
                    "Inventaire indisponible",
                    "Lance une recherche pour actualiser la liste des appareils.",
                    SUB,
                ),
                Section::Makers => (
                    '\u{e774}',
                    "Aucun fabricant associé",
                    "Actualise le catalogue ou consulte les offres de Windows Update.",
                    SUB,
                ),
            }
        };
        self.c.rect(
            [608, 341 + dy, 68, 68],
            34,
            if tint == ACCENT { ACCENT_BG } else { CARD },
        );
        self.c.glyph([608, 341 + dy, 68, 68], icon, 30, tint);
        self.c.mid([288, 423 + dy, 709, 35], title, -20, WHITE);
        self.c.mid([288, 462 + dy, 709, 27], hint, 14, SUB);
    }
    fn driver_line(&mut self, m: &Manager, row: Row, y: i32, index: usize) {
        let active = m.selected == Some(row);
        let b = [241, y, 789, 42];
        if index > 0 {
            self.c.rect([241, y - 1, 789, 1], 0, RULE);
        }
        let hover = self.bind(b, Act(D::Pick(row)));
        if hover {
            self.c.rect(b, 6, PC_BG);
        }
        if active {
            self.c.rect([241, y + 7, 2, 28], 0, ACCENT);
        }
        let mut show_icon = true;
        let (icon, title, sub, tag, tint) = match row {
            Row::Offer(i) => {
                let o = &m.scan.offers[i];
                let dev = m.device(row);
                let name = dev.map_or(&o.offer.title, |d| &d.name);
                let desc = if let Some(v) = o.offer.version() {
                    let old = dev
                        .map(|d| d.version.as_str())
                        .filter(|v| !v.is_empty())
                        .map_or(String::new(), |s| format!("{s}  →  "));
                    format!("{}   ·   {old}{v}", origin(o))
                } else {
                    format!("{}   ·   {}", origin(o), o.offer.title)
                };
                let (tag, tint) = if let Some(reason) = o.reason {
                    (reason.label(), SUB)
                } else if m.scan.reboot {
                    ("Redémarrage", YELLOW)
                } else if m.scan.error.is_some() {
                    ("À vérifier", YELLOW)
                } else {
                    show_icon = false;
                    let on = m.marked.contains(&i);
                    let hot = !m.busy() && self.bind([258, y, 40, 42], Act(D::Toggle(i)));
                    self.c.panel(
                        [269, y + 12, 18, 18],
                        5,
                        if on { ACCENT } else { SIDE },
                        if on || hot { ACCENT } else { FADE },
                    );
                    if on {
                        self.c.glyph([269, y + 12, 18, 18], '\u{e73e}', 12, BG)
                    }
                    if on {
                        ("Sélectionné", BLUE)
                    } else if dev.is_some_and(|d| d.missing()) {
                        ("Pilote manquant", YELLOW)
                    } else if o.offer.optional {
                        ("Facultatif", BLUE)
                    } else {
                        ("Disponible", MINT)
                    }
                };
                ('\u{e946}', name, desc, tag.to_string(), tint)
            }
            Row::Missing(i) => {
                let d = &m.scan.devices[i];
                (
                    '\u{e7ba}',
                    &d.name,
                    "Code 28   ·   Aucun pilote directement installable".into(),
                    "Manquant".into(),
                    YELLOW,
                )
            }
            Row::Device(i) => {
                let d = &m.scan.devices[i];
                let who = if d.provider.is_empty() {
                    &d.class
                } else {
                    &d.provider
                };
                let sub = if d.version.is_empty() {
                    who.clone()
                } else {
                    format!("{who}   ·   {}", d.version)
                };
                (
                    '\u{e950}',
                    &d.name,
                    sub,
                    d.health(),
                    if d.code == 0 { MINT } else { YELLOW },
                )
            }
            Row::Link(i) => {
                let l = &m.links[i];
                let sub = if let Some(Ok(v)) = &l.result {
                    v.clone()
                } else if !l.installed.is_empty() {
                    format!("{}   ·   {}", l.label, l.installed)
                } else {
                    l.label.to_string()
                };
                let (tag, tint) = match &l.result {
                    Some(Err(_)) => ("Indisponible", YELLOW),
                    Some(Ok(v))
                        if v.contains("plus récente") || v.contains("récente disponible") =>
                    {
                        ("À examiner", ACCENT)
                    }
                    Some(Ok(_)) => ("Version publiée", MINT),
                    None if l.source.is_some() => ("Vérifiable", BLUE),
                    _ => ("Site officiel", SUB),
                };
                ('\u{e774}', &l.title, sub, tag.to_string(), tint)
            }
            Row::History(i) => {
                let h = &m.history[i];
                (
                    '\u{e81c}',
                    &h.name,
                    h.date.clone(),
                    if h.failed {
                        "Interrompu"
                    } else if h.reboot {
                        "À redémarrer"
                    } else {
                        "Terminé"
                    }
                    .into(),
                    if h.failed || h.reboot { YELLOW } else { MINT },
                )
            }
        };
        if show_icon {
            self.c.glyph(
                [258, y, 40, 42],
                icon,
                17,
                if active { ACCENT } else { SUB },
            )
        }
        self.c.text(
            [304, y + 1, 531, 22],
            title,
            -14,
            if active { BLUE } else { WHITE },
        );
        self.c.text([304, y + 21, 532, 20], sub, 211, SUB);
        self.c.right([855, y, 145, 42], tag, 211, tint);
        self.c.glyph(
            [1006, y, 23, 42],
            if active { '\u{e70d}' } else { '\u{e76c}' },
            11,
            if active { BLUE } else { FADE },
        );
    }
}

impl Panel {
    fn driver_detail(&mut self, m: &Manager) {
        self.c.panel([241, 580, 803, 165], 10, DARK, EDGE);
        let all = m.rows.len();
        let page_size = m.page_size();
        if all > page_size {
            self.c.right(
                [833, 588, 117, 31],
                format!("{} – {} / {all}", m.first + 1, m.first + page_size),
                12,
                SUB,
            );
            if m.first > 0 {
                self.icon(
                    [958, 588, 31, 31],
                    '\u{e70e}',
                    14,
                    Act(D::Scroll(-(page_size as i32))),
                )
            }
            if m.first + page_size < all {
                self.icon(
                    [995, 588, 31, 31],
                    '\u{e70d}',
                    14,
                    Act(D::Scroll(page_size as i32)),
                )
            }
        }
        let mut title = match m.section {
            Section::Offers => "Installation sur confirmation",
            Section::Devices => "Périphériques présents",
            Section::Makers => "Pages officielles",
            Section::History => "Historique sur ce PC",
        }
        .to_string();
        let mut note=match m.section{
            Section::Offers=>"Coche les pilotes souhaités. Dendro App vérifiera de nouveau chaque appareil.".to_string(),
            Section::Makers=>format!("Catalogue intégré   ·   édition {}   ·   Les pages des fabricants s’ouvrent dans ton navigateur.",m.catalog.edition),
            Section::Devices=>"Sélectionne un appareil pour consulter les détails de son pilote.".to_string(),
            Section::History=>"Les dossiers exportés restent disponibles après une mise à jour de Dendro App.".to_string(),
        };
        let mut extra = String::new();
        let mut settings = true;
        match m.selected {
            Some(Row::Offer(i)) => {
                let o = &m.scan.offers[i];
                title = o.offer.title.clone();
                note = if m.scan.reboot {
                    "Windows attend un redémarrage avant une nouvelle installation.".into()
                } else if let Some(reason) = o.reason {
                    reason.explain().into()
                } else if let Some(err) = &m.scan.error {
                    err.clone()
                } else {
                    let check = if o.offer.package.is_some() {
                        "Empreinte ASUS et signature du pilote contrôlées avant installation."
                    } else {
                        "Installation par Windows Update après vérification de l’appareil."
                    };
                    let restart = if o.offer.reboot {
                        " Redémarrage possible."
                    } else {
                        ""
                    };
                    format!("{check}{restart}")
                };
                if o.allowed() && !m.scan.reboot && m.scan.error.is_none() {
                    self.button(
                        [260, 686, 164, 40],
                        if m.marked.contains(&i) {
                            "Retirer"
                        } else {
                            "Sélectionner"
                        },
                        Act(D::Toggle(i)),
                        false,
                        !m.busy(),
                    );
                    if m.marked.is_empty() {
                        self.button(
                            [805, 686, 219, 40],
                            "Mettre à jour ce pilote",
                            Act(D::Review(i)),
                            true,
                            m.can_review(i),
                        );
                    }
                    settings = false;
                    extra = "Sauvegarde des pilotes tiers concernés avant installation.".into();
                }
            }
            Some(r @ (Row::Device(_) | Row::Missing(_))) => {
                if let Some(d) = m.device(r) {
                    title = d.name.clone();
                    note = [&d.provider, &d.version, &d.inf]
                        .into_iter()
                        .map(|s| s.trim())
                        .filter(|s| !s.is_empty())
                        .collect::<Vec<_>>()
                        .join("   ·   ");
                    if d.missing() {
                        note = if note.is_empty() {
                            "Code 28   ·   Pilote absent".into()
                        } else {
                            format!("{note}   ·   Code 28")
                        };
                    } else if note.is_empty() {
                        note = d.health();
                    }
                    extra = if d.missing() {
                        "Windows signale un pilote manquant. Consulte les sources du fabricant."
                            .into()
                    } else if d.rollback_candidate() {
                        "Le retour dépend de la copie conservée par Windows. Une confirmation sera demandée.".into()
                    } else {
                        "Consulte l’onglet Pilote dans les propriétés Windows pour les actions disponibles.".into()
                    };
                    self.button(
                        [260, 686, 192, 40],
                        "Propriétés Windows",
                        Act(D::Properties),
                        false,
                        !m.writing(),
                    );
                    self.button(
                        [462, 686, 186, 40],
                        "Fabricants",
                        Act(D::FindMaker),
                        false,
                        true,
                    );
                    settings = false;
                    if m.section == Section::Devices && d.rollback_candidate() {
                        self.chip(
                            [658, 686, 177, 40],
                            "Pilote précédent",
                            Act(D::Request(Confirm::Rollback)),
                            false,
                            m.can_ask(Confirm::Rollback),
                        );
                    }
                    // La dernière colonne de Résultats appartient à la sélection,
                    // même si la ligne active est un périphérique sans pilote.
                    if m.section == Section::Devices {
                        self.chip(
                            [845, 686, 179, 40],
                            "Windows Update",
                            Act(D::Settings),
                            false,
                            !m.writing(),
                        );
                    }
                }
            }
            Some(Row::Link(i)) => {
                let l = &m.links[i];
                title = l.title.clone();
                note = match &l.result {
                    Some(Ok(s)) | Some(Err(s)) => s.clone(),
                    None if l.source.is_some() => format!(
                        "{}   ·   Version installée {}. Vérifie la dernière publication.",
                        l.label,
                        value(&l.installed)
                    ),
                    _ => format!(
                        "Consulte le support {} et sélectionne ton modèle exact.",
                        l.label
                    ),
                };
                extra=format!("Catalogue n° {}   ·   Les comparaisons constructeur restent indépendantes de Windows Update.",m.catalog.edition);
                self.button(
                    [260, 686, 145, 40],
                    "Site officiel",
                    Act(D::Support),
                    false,
                    !m.writing(),
                );
                self.button(
                    [414, 686, 169, 40],
                    "Vérifier",
                    Act(D::Check),
                    true,
                    l.source.is_some() && !m.busy(),
                );
                settings = false;
            }
            Some(Row::History(i)) => {
                let record = &m.history[i];
                title = record.name.clone();
                note = record.note.clone();
                extra = record.detail.clone();
                self.button(
                    [260, 686, 228, 40],
                    "Ouvrir la sauvegarde",
                    Act(D::Folder),
                    false,
                    record.folder.is_some(),
                );
                self.chip(
                    [804, 686, 220, 40],
                    "Consulter les appareils",
                    Act(D::Section(Section::Devices)),
                    false,
                    true,
                );
                settings = false;
            }
            None => {}
        }
        if let Some(work) = m.work() {
            if m.writing() {
                title = work.label().into();
                note = "Laisse Dendro App ouvert. Windows pourra demander une autorisation.".into()
            }
            extra = format!("{}   ·   {} s", work.label(), m.elapsed());
        } else if let Some(err) = &m.scan.error {
            if m.section == Section::Offers {
                extra = err.clone()
            }
        }
        self.c.text(
            [260, 588, if all > page_size { 563 } else { 758 }, 31],
            title,
            -16,
            WHITE,
        );
        self.c.text([260, 621, 762, 25], note, 14, SOFT);
        self.c.text([260, 647, 762, 23], extra, 13, SUB);
        if settings && m.section != Section::Makers {
            self.chip(
                [260, 686, 171, 40],
                "Windows Update",
                Act(D::Settings),
                false,
                !m.writing(),
            )
        }
        if m.section == Section::Makers {
            self.chip(
                [600, 686, 212, 40],
                "Actualiser le catalogue",
                Act(D::RefreshCatalog),
                false,
                !m.busy(),
            );
            self.chip(
                [820, 686, 204, 40],
                "Tout vérifier",
                Act(D::CheckAll),
                false,
                !m.busy() && m.links.iter().any(|l| l.source.is_some()),
            )
        }
        if m.section == Section::Offers && !m.marked.is_empty() {
            self.chip(
                [659, 686, 138, 40],
                "Tout retirer",
                Act(D::Clear),
                false,
                !m.busy(),
            );
            let label = format!("Installer la sélection ({})", m.marked.len());
            self.button(
                [805, 686, 219, 40],
                label,
                Act(D::Request(Confirm::Install)),
                true,
                m.can_ask(Confirm::Install),
            );
        }
    }

    pub(super) fn confirm_drivers(&mut self, s: &App, which: Confirm) {
        let m = &s.drivers;
        let backup = which == Confirm::Backup;
        let rollback = which == Confirm::Rollback;
        let n = m.marked.len() as i32;
        let height = if rollback {
            388
        } else if backup {
            332
        } else {
            330 + n * 38
        };
        let top = (H - height) / 2;
        self.c
            .panel([308, top, 714, height], 16, 0x141412, 0x393935);
        self.c
            .glyph([334, top + 24, 36, 37], '\u{ea18}', 23, ACCENT);
        self.c.text(
            [383, top + 22, 613, 40],
            if rollback {
                "Revenir au pilote précédent ?".into()
            } else if backup {
                "Sauvegarder les pilotes tiers ?".into()
            } else {
                format!("Confirmer l’installation ({n})")
            },
            -23,
            WHITE,
        );
        let mut y = top + 80;
        if rollback {
            if let Some(d) = m.selected.and_then(|r| m.device(r)) {
                self.c.text([340, y, 642, 27], &d.name, -16, WHITE);
                self.c.text(
                    [340, y + 30, 642, 26],
                    format!("Pilote actif    {}   ·   {}", d.provider, d.version),
                    14,
                    ACCENT,
                );
            }
            y += 72;
            for line in [
                "Dendro App exportera d’abord le pilote actuel.",
                "Windows tentera de rétablir sa version précédente, si elle existe.",
                "L’appareil peut se déconnecter. Enregistre ton travail avant de poursuivre.",
                "Dendro App ne redémarrera pas ton PC.",
            ] {
                self.c.text([340, y, 640, 30], line, 14, SOFT);
                y += 30;
            }
        } else if backup {
            for msg in [
                "Windows exportera les paquets de pilotes tiers dans un nouveau dossier.",
                "Les pilotes intégrés à Windows sont exclus de cet export.",
                "Prévois plusieurs Go libres sur le disque système.",
                "Retrouve le dossier depuis Pilotes, dans Historique.",
            ] {
                self.c.text([340, y, 654, 32], msg, 15, SOFT);
                y += 32
            }
        } else {
            for o in m.selection() {
                let name = o
                    .device
                    .map(|i| m.scan.devices[i].name.as_str())
                    .unwrap_or("Périphérique");
                self.c.rect([336, y, 658, 35], 6, SIDE);
                self.c.text([346, y, 357, 35], name, -14, WHITE);
                self.c.right(
                    [707, y, 273, 35],
                    format!(
                        "{}   ·   {}",
                        origin(o),
                        o.offer.version().unwrap_or("Pilote")
                    ),
                    13,
                    ACCENT,
                );
                y += 38;
            }
            y += 10;
            for msg in [
                "Windows va demander l’autorisation. Les pilotes tiers concernés seront exportés.",
                "La connexion réseau, l’image ou le son peuvent être interrompus temporairement.",
                "Enregistre ton travail et ferme tes jeux avant de continuer.",
                "Si un redémarrage est nécessaire, Dendro App s’arrêtera entre deux pilotes.",
            ] {
                self.c.text([340, y, 654, 29], msg, 14, SOFT);
                y += 29;
            }
        }
        let y = top + height - 84;
        self.c.rect([337, y, 656, 1], 0, EDGE);
        self.button([338, y + 19, 123, 43], "Annuler", A::Cancel, false, true);
        self.button(
            [729, y + 19, 263, 43],
            if rollback {
                "Demander la restauration"
            } else if backup {
                "Exporter les pilotes"
            } else {
                "Télécharger et installer"
            },
            A::Confirm,
            true,
            m.can_ask(which),
        )
    }
}
