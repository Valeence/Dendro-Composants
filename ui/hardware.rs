use super::text::two_lines;
use super::*;
use crate::inventory::{Action as D, Entry, Group, Inventory, Row, ROWS};
use A::Hardware as Hdw;

fn temperature(pc: &Inventory, app: &App, i: usize) -> Option<String> {
    pc.temp(i, &app.cooling).map(|t| format!("{t} °C"))
}
fn value(s: &str) -> &str {
    if s.is_empty() {
        "—"
    } else {
        s
    }
}

impl Panel {
    pub(super) fn hardware(&mut self, app: &App) {
        self.components_bar(app);
        let pc = &app.inventory;
        let subtitle = if pc.busy() {
            "Lecture de la configuration Windows…".to_string()
        } else if let Some(e) = &pc.error {
            e.clone()
        } else {
            format!(
                "{} éléments    ·    Clic droit pour les actions",
                pc.entries.len()
            )
        };
        self.c.text([289, 54, 247, 38], "Inventaire", -19, WHITE);
        let updates = app.drivers.count();
        if updates > 0 && app.drivers.scan.error.is_none() && !app.drivers.scan.reboot {
            let count = if updates == 1 {
                "1 mise à jour de pilote".to_owned()
            } else {
                format!("{updates} mises à jour de pilotes")
            };
            let b = [289, 92, 225, 27];
            let hot = self.bind(b, A::Driver(crate::drivers::Action::Open(true)));
            self.c.text(
                b,
                format!("{count}  →"),
                13,
                if hot { WHITE } else { 0x9cc4ff },
            );
        } else {
            self.c
                .text([289, 92, 236, 27], "PÉRIPHÉRIQUES DÉTECTÉS", 211, SUB);
        }
        self.c.right([527, 92, 515, 27], subtitle, 13, SUB);
        self.field(app, Field::Device, [550, 55, 235, 36], "Rechercher…");
        self.chip(
            [795, 55, 114, 36],
            "Ma tour 3D",
            A::Model(crate::configuration::Action::Open),
            false,
            !app.cooling.sending,
        );
        if !pc.search.is_empty() {
            self.icon([753, 58, 28, 29], '\u{e711}', 12, Hdw(D::Clear))
        } else if app.focus.as_ref().is_none_or(|(f, _)| *f != Field::Device) {
            self.c.right([716, 55, 62, 36], "Ctrl + F", 211, SUB)
        }
        self.button(
            [919, 55, 125, 36],
            if pc.busy() {
                "Détection…"
            } else {
                "Actualiser"
            },
            Hdw(D::Refresh),
            false,
            !pc.busy() && !pc.checking(),
        );
        self.c.rect([289, 124, 310, 1], 0, 0x262624);
        self.c.panel([626, 124, 418, 621], 11, PC_BG, EDGE);
        if pc.rows.is_empty() {
            self.c.glyph([305, 316, 292, 64], '\u{e770}', 36, SUB);
            self.c.mid(
                [305, 390, 292, 30],
                if pc.busy() {
                    "Détection en cours…"
                } else if pc.error.is_some() {
                    "Relevé indisponible"
                } else {
                    "Aucun résultat"
                },
                -16,
                WHITE,
            );
            if !pc.search.is_empty() {
                self.button(
                    [355, 443, 192, 37],
                    "Effacer la recherche",
                    Hdw(D::Clear),
                    false,
                    true,
                );
            }
        }
        for (line, &row) in pc.rows.iter().skip(pc.first).take(ROWS).enumerate() {
            let y = 134 + line as i32 * 43;
            let b = [299, y, 300, 41];
            let group = match row {
                Row::Group(g, _) => g,
                Row::Device(i) => pc.entries[i].group(),
            };
            let indent = if group.nested() { 18 } else { 0 };
            if group.nested() {
                let last = pc.first + line + 1 == pc.rows.len();
                self.c
                    .rect([314, y - 1, 1, if last { 22 } else { 43 }], 0, EDGE);
                if matches!(row, Row::Group(..)) {
                    self.c.rect([314, y + 20, 7, 1], 0, EDGE);
                }
            }
            let tile = [b[0] + indent, y, b[2] - indent, b[3]];
            match row {
                Row::Group(g, count) => {
                    let open = pc.open(g);
                    let hover = self.bind(b, Hdw(D::Toggle(g)));
                    if !g.nested() && line > 0 {
                        self.c.rect([289, y - 1, 310, 1], 0, 0x262624);
                    }
                    if hover {
                        self.c.rect(tile, 6, CARD);
                    }
                    let (label, icon) = g.info();
                    self.c.glyph(
                        [304 + indent, y, 25, 41],
                        icon,
                        16,
                        if open { ACCENT } else { SUB },
                    );
                    self.c.text(
                        [337 + indent, y, 196 - indent, 41],
                        label,
                        if g.nested() { -13 } else { -14 },
                        if open { WHITE } else { SOFT },
                    );
                    self.c.right([533, y, 33, 41], count, 211, SUB);
                    self.c.glyph(
                        [569, y, 27, 41],
                        if open { '\u{e70d}' } else { '\u{e76c}' },
                        11,
                        if open { ACCENT } else { SUB },
                    );
                }
                Row::Device(i) => {
                    let e = &pc.entries[i];
                    let active = pc.selected == Some(i);
                    let hover = self.bind(b, Hdw(D::Choose(i)));
                    if hover {
                        self.c.rect(tile, 6, CARD);
                    }
                    if active {
                        self.c.rect([tile[0], y + 8, 2, 25], 0, ACCENT);
                    }
                    let t = temperature(pc, app, i);
                    let warn = !matches!(e.status.as_str(), "OK" | "");
                    self.c.dot(
                        320 + indent,
                        y + 21,
                        3,
                        if warn {
                            RED
                        } else if active {
                            ACCENT
                        } else {
                            FADE
                        },
                    );
                    let disk = group == Group::Disks;
                    let width = if t.is_some() { 199 } else { 251 };
                    self.c.text(
                        [336 + indent, y, width - indent, if disk { 23 } else { 41 }],
                        &e.name,
                        if active { -13 } else { 13 },
                        if active { 0x9cc4ff } else { WHITE },
                    );
                    if disk {
                        self.c.text(
                            [336, y + 21, width, 18],
                            e.disk_summary(),
                            12,
                            if active { SOFT } else { SUB },
                        );
                    }
                    if let Some(t) = t {
                        self.c.right(
                            [537, y, 51, 41],
                            t,
                            211,
                            if active { 0x9cc4ff } else { SOFT },
                        )
                    }
                }
            }
        }
        let count = pc.rows.len();
        if count > ROWS {
            let height = (554 * ROWS / count).max(16) as i32;
            let pos = (554 - height) * pc.first as i32 / (count - ROWS) as i32;
            self.c.rect([604, 135 + pos, 3, height], 1, 0x435565);
        }
        self.c.rect([289, 699, 310, 1], 0, EDGE);
        if count > 0 {
            self.chip(
                [301, 705, 105, 32],
                "Tout replier",
                Hdw(D::Collapse),
                false,
                pc.can_collapse(),
            );
        }
        if count > ROWS {
            self.c.mid(
                [410, 702, 111, 39],
                format!("{} – {} / {}", pc.first + 1, pc.first + ROWS, count),
                12,
                SUB,
            );
        }
        if pc.first > 0 {
            self.icon([522, 705, 33, 32], '\u{e70e}', 14, Hdw(D::Scroll(-12)))
        }
        if pc.first + ROWS < count {
            self.icon([563, 705, 33, 32], '\u{e70d}', 14, Hdw(D::Scroll(12)))
        }
        if let (Some(i), Some(e)) = (pc.selected, pc.selected()) {
            let (top, next) = two_lines(&e.name, 32);
            self.c.text([646, 138, 326, 28], top, -18, WHITE);
            self.c.text(
                [646, 165, 373, 23],
                if next.is_empty() { e.category() } else { next },
                14,
                if next.is_empty() { SUB } else { WHITE },
            );
            self.icon([984, 139, 39, 36], '\u{e712}', 19, Hdw(D::Menu(i)));
            if let Some(frame) = &pc.preview {
                self.c.animated_sprite([644, 201, 194, 172], frame);
                self.chip(
                    [646, 373, 190, 30],
                    if pc
                        .preview_piece
                        .as_ref()
                        .is_some_and(|p| p.source == crate::configuration::Source::Approximate)
                    {
                        "Vue 3D générique  ↗"
                    } else {
                        "Vue 3D  ↗"
                    },
                    Hdw(D::View3d),
                    false,
                    !app.cooling.sending,
                );
            } else {
                self.c.rect([646, 201, 190, 202], 11, SIDE);
                self.c
                    .glyph([646, 227, 190, 93], e.group().info().1, 44, ACCENT);
                self.c.mid([652, 313, 178, 38], value(&e.bus), -14, SOFT)
            }
            self.c.text([859, 209, 170, 24], "TEMPÉRATURE", 211, SUB);
            let temp = temperature(pc, app, i);
            if let Some(temp) = temp {
                self.c.text([858, 233, 165, 50], temp, -29, ACCENT)
            } else if (e.kind == "cpu" || (e.kind == "gpu" && e.name.starts_with("NVIDIA")))
                && crate::suite::modules().pc
                && !app.cooling.connected()
            {
                self.chip(
                    [859, 241, 161, 33],
                    "Voir Mon PC",
                    A::Tab(Page::Home),
                    false,
                    true,
                )
            } else {
                self.c.text([859, 239, 165, 34], "Non disponible", 14, SOFT);
            }
            self.c.rect([859, 293, 163, 1], 0, EDGE);
            self.c.text([859, 307, 165, 24], "ÉTAT", 211, SUB);
            let (status, ink) = match e.status.as_str() {
                "OK" => ("Fonctionnel", 0x9cc4ff),
                "" => ("Non renseigné", SUB),
                v => (v, RED),
            };
            self.c.dot(864, 351, 4, ink);
            self.c.text([877, 335, 151, 31], status, -13, ink);
            if pc.menu {
                self.hardware_menu(app, e)
            } else {
                self.hardware_details(pc, i, e)
            }
        } else {
            self.c.glyph([648, 327, 374, 63], '\u{e7f8}', 39, FADE);
            self.c
                .mid([648, 396, 374, 37], "Sélectionne un composant", -17, SOFT);
            self.c.mid(
                [648, 438, 374, 31],
                "Ses informations apparaîtront ici.",
                14,
                SUB,
            );
        }
    }

    fn hardware_details(&mut self, pc: &Inventory, i: usize, e: &Entry) {
        let description = if e.bus.is_empty() || pc.preview.is_none() {
            e.detail.clone()
        } else if e.detail.is_empty() {
            e.bus.clone()
        } else {
            format!("{}  ·  {}", e.bus, e.detail)
        };
        let origin = match (e.provider.as_str(), e.date.as_str()) {
            (p, "") => p.into(),
            ("", d) => d.into(),
            (p, d) => format!("{p}  ·  {d}"),
        };
        let mut fields = vec![("Fabricant", e.maker.as_str()), ("Détails", &description)];
        if e.model != e.name {
            fields.push(("Référence", &e.model))
        }
        if !e.firmware.is_empty() {
            fields.push((
                if e.kind == "board" {
                    "BIOS"
                } else {
                    "Firmware"
                },
                &e.firmware,
            ))
        }
        if e.kind == "chipset" {
            fields.push(("Version du lot", &e.driver))
        } else if !e.id.is_empty() || !e.driver.is_empty() {
            fields.push(("Pilote Windows", &e.driver));
            if !origin.is_empty() {
                fields.push(("Publié par", &origin))
            }
        }
        for (n, (label, v)) in fields.iter().take(6).enumerate() {
            let y = 413 + n as i32 * 26;
            self.c.text([646, y, 110, 26], label, 211, SUB);
            self.c.right([749, y, 275, 26], value(v), -13, WHITE);
        }
        self.c.rect([646, 573, 378, 1], 0, EDGE);
        let source = pc.vendor();
        let fallback = if let Some((name, firmware)) = source {
            let topic = if e.kind == "board" {
                "BIOS"
            } else if firmware {
                "Firmware"
            } else if name == "AMD" {
                "Graphiques Radeon"
            } else {
                "Pilote"
            };
            format!("{topic}  ·  Recherche directe chez {name}")
        } else if e.properties() {
            "Pilote à vérifier dans les propriétés Windows.".into()
        } else {
            "Aucune source de mise à jour identifiée.".into()
        };
        let (msg, ink) = if pc.this_check() {
            (
                String::from("Recherche en cours auprès du constructeur…"),
                SOFT,
            )
        } else {
            match pc.result() {
                Some(Ok(r)) => (r.clone(), ACCENT),
                Some(Err(e)) => (e.clone(), RED),
                None => (fallback, SOFT),
            }
        };
        let (line, rest) = two_lines(&msg, 53);
        self.c.text([646, 580, 377, 23], line, 13, ink);
        self.c.text([646, 602, 377, 23], rest, 13, ink);
        if source.is_some() {
            let width = if pc.result().is_some() {
                self.button(
                    [895, 635, 129, 41],
                    "Site officiel  ↗",
                    Hdw(D::Support),
                    false,
                    true,
                );
                238
            } else {
                378
            };
            self.button(
                [646, 635, width, 41],
                "Rechercher une mise à jour",
                Hdw(D::Check),
                true,
                !pc.busy() && !pc.checking(),
            );
        } else {
            self.button(
                [646, 635, 378, 41],
                "Gestionnaire de périphériques",
                Hdw(D::Manager),
                false,
                true,
            );
        }
        self.button(
            [646, 687, 238, 39],
            "Propriétés Windows",
            Hdw(D::Properties),
            false,
            e.properties() && !pc.busy(),
        );
        self.button(
            [895, 687, 129, 39],
            "Actions…",
            Hdw(D::Menu(i)),
            false,
            true,
        );
    }
    fn hardware_menu(&mut self, app: &App, e: &Entry) {
        let pc = &app.inventory;
        self.bind([625, 124, 420, 618], Hdw(D::Dismiss));
        self.c.panel([639, 414, 392, 318], 12, 0x202835, 0x364355);
        self.c
            .text([659, 424, 312, 30], "ACTIONS DU PÉRIPHÉRIQUE", -12, SUB);
        self.icon([985, 422, 32, 31], '\u{e711}', 12, Hdw(D::Dismiss));
        let vendor = pc.vendor().is_some();
        let choices = [
            (
                '\u{e895}',
                "Rechercher une mise à jour",
                D::Check,
                vendor && !pc.checking() && !pc.busy(),
            ),
            ('\u{e8a7}', "Site du constructeur", D::Support, vendor),
            (
                '\u{e946}',
                "Propriétés Windows",
                D::Properties,
                e.properties() && !pc.busy(),
            ),
            (
                '\u{e770}',
                "Gestionnaire de périphériques",
                D::Manager,
                true,
            ),
            (
                '\u{e72c}',
                "Actualiser l’inventaire",
                D::Refresh,
                !pc.busy() && !pc.checking(),
            ),
        ];
        for (n, (icon, label, action, enabled)) in choices.into_iter().enumerate() {
            let y = 459 + n as i32 * 41;
            let b = [648, y, 374, 40];
            let hot = enabled && self.bind(b, Hdw(action));
            if hot {
                self.c.rect(b, 8, 0x303f4d)
            }
            self.c.glyph(
                [654, y, 35, 40],
                icon,
                15,
                if enabled { ACCENT } else { FADE },
            );
            self.c.text(
                [698, y, 310, 40],
                label,
                -14,
                if enabled { WHITE } else { FADE },
            );
        }
        self.c.rect([659, 670, 350, 1], 0, 0x394659);
        self.c.text(
            [659, 677, 356, 22],
            "Dans Windows, ouvre l’onglet Pilote pour mettre",
            13,
            SOFT,
        );
        self.c.text(
            [659, 699, 356, 22],
            "à jour, désactiver ou désinstaller le périphérique.",
            13,
            SOFT,
        );
        self.bind([984, 139, 39, 36], Hdw(D::Dismiss));
    }
}
