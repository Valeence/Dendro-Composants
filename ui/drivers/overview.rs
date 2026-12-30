//! Le premier écran propose une recherche explicite, sans lancer Windows Update.
//! Après la recherche, le même état occupe un bandeau au-dessus des résultats.
use super::*;

struct Status {
    title: String,
    note: String,
    icon: char,
    ink: Ink,
}

fn devices(m: &Manager) -> String {
    let n = m.scan.devices.len();
    let missing = m.missing();
    let total = if n == 1 {
        "1 appareil".into()
    } else {
        format!("{n} appareils")
    };
    match missing {
        0 => format!("{total}   ·   Versions installées"),
        1 => format!("{total}   ·   1 pilote manquant"),
        _ => format!("{total}   ·   {missing} pilotes manquants"),
    }
}

fn status(m: &Manager) -> Status {
    let (title, icon, ink) = if let Some(work) = m.work().filter(|w| *w != WorkKind::Read) {
        (work.label().into(), '\u{e895}', BLUE)
    } else if m.scan.reboot {
        ("Redémarrage requis".into(), '\u{e777}', YELLOW)
    } else if m.scan.error.is_some() {
        ("Recherche incomplète".into(), '\u{e7ba}', YELLOW)
    } else if m.checked.is_none() {
        let title = if m.overview() {
            "Mises à jour des pilotes"
        } else {
            "Vérifie tes pilotes"
        };
        (title.into(), '\u{e896}', BLUE)
    } else {
        match m.count() {
            0 if m.missing() != 0 || !m.scan.offers.is_empty() || m.scan.oem_note.is_some() => {
                ("Aucun pilote à installer".into(), '\u{e946}', YELLOW)
            }
            0 => ("Aucun nouveau pilote trouvé".into(), '\u{e73e}', MINT),
            1 => ("1 mise à jour de pilote".into(), '\u{e896}', BLUE),
            n => (format!("{n} mises à jour de pilotes"), '\u{e896}', BLUE),
        }
    };
    let note = if let Some(job) = m.work() {
        if job == WorkKind::Read {
            "Détection des appareils de ce PC…".into()
        } else if m.writing() {
            format!(
                "Laisse Dendro ouvert pendant l’opération.   ·   {} s",
                m.elapsed()
            )
        } else {
            format!(
                "Tu peux utiliser les autres onglets.   ·   {} s",
                m.elapsed()
            )
        }
    } else if m.scan.reboot {
        "Redémarre Windows avant d’installer d’autres pilotes.".into()
    } else if let Some(err) = &m.scan.error {
        err.clone()
    } else if let Some((msg, _)) = &m.message {
        msg.clone()
    } else if let Some(note) = &m.scan.oem_note {
        note.clone()
    } else if let Some(when) = &m.checked {
        format!("Dernière recherche   ·   {when}")
    } else if m.bios.is_some() {
        "Vérifie tes pilotes et le BIOS de ta carte mère.".into()
    } else {
        "Trouve les pilotes compatibles avec ton PC.".into()
    };
    Status {
        title,
        icon,
        note,
        ink,
    }
}

impl Panel {
    // Carte électronique et piste de téléchargement dessinées à l’échelle de la fenêtre.
    fn driver_chip(&mut self, icon: char, ink: Ink) {
        let (x, y) = (884, 231);
        for dx in -8..=8 {
            for dy in -6..=6 {
                self.c.rect([x + dx * 16, y + dy * 16, 2, 2], 1, 0x292a28);
            }
        }
        for side in [-1, 1] {
            for j in -2_i32..=2 {
                let v = j * 16;
                let branch = 74 + (j + 2) % 3 * 10;
                let end = 126 + (j + 2) % 2 * 12;
                let dy = j * 31;
                let color = if j == side { 0x3d8bff } else { 0x314965 };
                self.c.line(
                    &[
                        (x + side * 51, y + v),
                        (x + side * branch, y + v),
                        (x + side * (branch + (dy - v).abs()), y + dy),
                        (x + side * end, y + dy),
                    ],
                    1.5,
                    color,
                );
                self.c.dot(x + side * end, y + dy, 3, color);
                self.c
                    .rect([x + side * 56 - 6, y + v - 2, 12, 4], 2, 0x629be1);
                self.c
                    .rect([x + v - 2, y + side * 56 - 6, 4, 12], 2, 0x629be1);
            }
            for j in -1_i32..=1 {
                self.c.line(
                    &[
                        (x + j * 16, y + side * 60),
                        (x + j * 16, y + side * 75),
                        (x + j * 37, y + side * 96),
                    ],
                    1.5,
                    0x254362,
                );
                self.c.dot(x + j * 37, y + side * 96, 3, 0x305985);
            }
        }
        self.c
            .panel([x - 52, y - 52, 104, 104], 15, 0x162336, 0x508de7);
        self.c
            .panel([x - 40, y - 40, 80, 80], 10, 0x101b2a, 0x315071);
        self.c.dot(x - 32, y - 32, 2, 0x5ca0fe);
        self.c.glyph([x - 35, y - 35, 70, 70], icon, 40, ink);
    }

    fn search_drivers(&mut self, b: Box2, m: &Manager, primary: bool) {
        let searching = m.work() == Some(WorkKind::Search);
        let (label, content_width) = if searching {
            ("Recherche en cours…", 184)
        } else if m.scan.error.is_some()
            || m.message.as_ref().is_some_and(|v| v.1) && m.checked.is_none()
        {
            ("Réessayer la recherche", 192)
        } else if m.checked.is_some() {
            ("Rechercher à nouveau", 190)
        } else {
            ("Rechercher les mises à jour", 218)
        };
        let [x, y, w, h] = b;
        let hot = !m.busy() && self.bind(b, Act(D::Analyze));
        let (bg, fg) = if m.busy() {
            (0x222b37, 0xa2b4c9)
        } else if primary {
            (if hot { 0xffffff } else { WHITE }, BG)
        } else {
            (if hot { 0x293f5d } else { 0x1b2c44 }, 0xb7daff)
        };
        self.c.rect(b, 6, bg);
        let pad = (w - content_width) / 2;
        self.c.glyph([x + pad, y, 22, h], '\u{e895}', 17, fg);
        self.c
            .mid([x + pad + 26, y, w - 2 * pad - 26, h], label, -15, fg);
    }

    fn bios_card(
        &mut self,
        bios: &dr::bios::Monitor,
        y: i32,
        height: i32,
        enabled: bool,
        can_open: bool,
    ) {
        use crate::inventory::vendor_asus::BOARD;
        use dr::bios::State;
        use std::cmp::Ordering;

        let local = bios
            .installed
            .as_ref()
            .map_or_else(|| "BIOS".into(), |v| format!("BIOS {v}"));
        let board = format!("ASUS {BOARD}");
        let (title, detail, ink) = match &bios.state {
            State::Idle if !bios.assisted => (
                format!("{local}   ·   Windows Update"),
                bios.board.clone(),
                WHITE,
            ),
            State::Idle => (
                match bios.installed {
                    Some(_) => format!("{local}   ·   Version installée"),
                    None => "BIOS   ·   Version installée inconnue".into(),
                },
                board,
                WHITE,
            ),
            State::Checking(_) => (format!("{local}   ·   Vérification en cours…"), board, BLUE),
            State::Unavailable(reason) => (
                format!("{local}   ·   Vérification indisponible"),
                reason.clone(),
                YELLOW,
            ),
            State::Ready(release) => {
                let latest = &release.version;
                let date = release
                    .date
                    .as_ref()
                    .map_or_else(String::new, |d| format!("   ·   {d}"));
                match bios.compare() {
                    Some(Ordering::Less) => (
                        format!("{local}  →  {latest}   ·   Mise à jour disponible"),
                        format!("{board}{date}"),
                        BLUE,
                    ),
                    Some(Ordering::Equal) => (
                        format!("{local}   ·   À jour"),
                        format!("{board}{date}"),
                        MINT,
                    ),
                    Some(Ordering::Greater) => (
                        format!("{local}   ·   Version installée plus récente"),
                        format!("{BOARD}   ·   Stable {latest}{date}"),
                        WHITE,
                    ),
                    None => (
                        "BIOS   ·   Version installée non reconnue".into(),
                        format!("{BOARD}   ·   Stable {latest}{date}"),
                        YELLOW,
                    ),
                }
            }
        };
        let cy = y + height / 2;
        self.c.rect([241, y + height, 803, 1], 0, RULE);
        self.c.glyph([258, y, 47, height], '\u{e950}', 22, ink);
        let width = if bios.assisted { 395 } else { 492 };
        self.c.text([312, cy - 25, width, 26], title, -15, ink);
        self.c.text(
            [312, cy + 1, width, 22],
            bios.announcement().unwrap_or(&detail),
            13,
            SUB,
        );
        if !bios.assisted {
            self.button(
                [826, cy - 18, 200, 36],
                "Options du BIOS",
                Act(D::Bios(dr::bios::Action::Open)),
                false,
                can_open,
            );
            return;
        }
        self.button(
            [720, cy - 18, 99, 36],
            if bios.checking() {
                "En cours…"
            } else if matches!(bios.state, State::Unavailable(_)) {
                "Réessayer"
            } else {
                "Vérifier"
            },
            Act(D::CheckBios),
            false,
            enabled && !bios.checking(),
        );
        self.button(
            [827, cy - 18, 106, 36],
            if bios.compare() == Some(Ordering::Less) {
                "Mettre à jour"
            } else {
                "Options"
            },
            Act(D::Bios(dr::bios::Action::Open)),
            false,
            can_open,
        );
        let b = [941, cy - 18, 85, 36];
        let hot = enabled && self.bind(b, Act(D::BiosSupport));
        let fg = if !enabled {
            FADE
        } else if hot {
            WHITE
        } else {
            BLUE
        };
        if hot {
            self.c.rect(b, 6, CARD);
        }
        self.c.mid([945, cy - 18, 51, 36], "ASUS", -13, fg);
        self.c.glyph([994, cy - 18, 23, 36], '\u{e8a7}', 13, fg);
    }

    pub(super) fn driver_overview(&mut self, m: &Manager) {
        let state = status(m);
        self.c.panel([241, 107, 803, 248], 11, PC_BG, EDGE);
        self.driver_chip(state.icon, state.ink);
        let warning = state.ink == YELLOW || m.message.as_ref().is_some_and(|v| v.1);
        self.c.text([272, 135, 467, 48], state.title, -27, WHITE);
        let (first, rest) = text::two_lines(&state.note, 56);
        self.c.text(
            [273, 191, 458, 27],
            first,
            16,
            if warning { YELLOW } else { SOFT },
        );
        let detail = if !rest.is_empty() {
            rest
        } else if m.writing() {
            "Windows peut demander une autorisation."
        } else if m.checked.is_some() && !m.scan.reboot {
            "Consulte aussi les sites des fabricants."
        } else {
            "Tu choisis les pilotes à installer."
        };
        self.c.text([273, 217, 458, 27], detail, 16, SOFT);
        self.search_drivers([273, 270, 276, 50], m, true);
        if !m.busy() {
            self.c.panel([563, 284, 31, 22], 4, CARD, 0x373733);
            self.c.mid([563, 284, 31, 22], "F5", 211, SUB);
        }

        let (auto_y, caption_y, list_y, row_h) = if let Some(bios) = &m.bios {
            self.bios_card(bios, 367, 72, !m.writing(), !m.busy());
            (483, 521, 564, 59)
        } else {
            (409, 466, 513, 73)
        };

        self.c
            .glyph([258, auto_y - 27, 47, 54], '\u{e823}', 21, SOFT);
        self.c.text(
            [318, auto_y - 27, 620, 27],
            "Recherche au démarrage",
            -16,
            WHITE,
        );
        self.c.text(
            [318, auto_y, 625, 23],
            if m.bios.is_some() {
                "Vérifier les pilotes et le BIOS à l’ouverture de Dendro, sans rien installer."
            } else {
                "Vérifier les mises à jour à l’ouverture de Dendro, sans les installer."
            },
            14,
            SUB,
        );
        self.toggle([956, auto_y - 26, 60, 52], Act(D::Auto), m.automatic, true);
        self.c
            .text([242, caption_y, 580, 35], "GÉRER MES PILOTES", 211, SUB);
        if !m.writing() {
            let b = [867, caption_y - 1, 177, 38];
            let hot = self.bind(b, Act(D::Settings));
            let ink = if hot { WHITE } else { BLUE };
            self.c
                .right([867, caption_y - 1, 146, 38], "Windows Update", -14, ink);
            self.c
                .glyph([1017, caption_y - 1, 27, 38], '\u{e8a7}', 14, ink);
        }
        self.c.rect([241, list_y + 3 * row_h, 803, 1], 0, RULE);
        let detected = if m.scan.devices.is_empty() {
            "Versions installées et pilotes manquants".into()
        } else {
            devices(m)
        };
        for (i, (section, icon, label, detail)) in [
            (Section::Devices, '\u{e950}', "Appareils", detected.as_str()),
            (
                Section::Makers,
                '\u{e774}',
                "Fabricants",
                "Comparer les versions et accéder aux sites officiels",
            ),
            (
                Section::History,
                '\u{e81c}',
                "Historique",
                "Retrouver les installations et les sauvegardes",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let y = list_y + 1 + i as i32 * row_h;
            let center = y + row_h / 2;
            let b = [241, y + 3, 803, row_h - 6];
            self.c.rect([241, y, 803, 1], 0, RULE);
            let hot = self.bind(b, Act(D::Section(section)));
            if hot {
                self.c.rect(b, 9, CARD);
            }
            self.c.text(
                [241, y, 30, row_h],
                format!("{:02}", i + 1),
                211,
                if hot { BLUE } else { FADE },
            );
            self.c
                .glyph([267, y, 40, row_h], icon, 17, if hot { BLUE } else { SUB });
            self.c.text([318, center - 25, 590, 25], label, -15, WHITE);
            self.c.text(
                [318, center + 1, 620, 23],
                detail,
                14,
                if section == Section::Devices && m.missing() > 0 {
                    YELLOW
                } else {
                    SUB
                },
            );
            if section == Section::Devices {
                self.c.panel([904, center - 10, 72, 20], 4, CARD, 0x393834);
                self.c.mid([904, center - 10, 72, 20], "Ctrl + F", 211, SUB);
            }
            self.c.glyph(
                [983, y, 43, row_h],
                '\u{e72a}',
                13,
                if hot { WHITE } else { SUB },
            );
        }
    }

    pub(super) fn driver_summary(&mut self, m: &Manager) {
        let state = status(m);
        let compact = m.bios.is_some();
        let mid = if compact { 149 } else { 164 };
        let h = if compact { 98 } else { 122 };
        self.c.panel([241, mid - h / 2, 803, h], 10, PC_BG, EDGE);
        if let Some(bios) = &m.bios {
            self.bios_card(bios, 208, 64, !m.writing(), !m.busy());
        }
        self.c.panel([261, mid - 29, 58, 58], 9, CARD, EDGE);
        self.c
            .glyph([261, mid - 29, 58, 58], state.icon, 26, state.ink);
        self.c
            .text([338, mid - 44, 426, 34], state.title, -22, WHITE);
        let warning = state.ink == YELLOW || m.message.as_ref().is_some_and(|v| v.1);
        self.c.text(
            [339, mid - 12, 424, 24],
            state.note,
            14,
            if warning { YELLOW } else { SOFT },
        );
        if !m.scan.devices.is_empty() {
            self.c.text(
                [339, mid + 12, 424, 23],
                devices(m),
                211,
                if m.missing() != 0 { YELLOW } else { SUB },
            );
        }
        let actionable = m.section == Section::Offers
            && m.count() != 0
            && m.scan.error.is_none()
            && !m.scan.reboot;
        self.search_drivers([779, mid - 41, 245, 42], m, !actionable);
        self.c
            .text([787, mid + 6, 178, 30], "Recherche au démarrage", -14, SOFT);
        self.toggle([973, mid + 4, 49, 34], Act(D::Auto), m.automatic, true);
    }
}
