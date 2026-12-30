//! Les trois modes partagent la comparaison et les contrôles. Chaque bouton
//! d’écriture ou de redémarrage débouche sur sa propre confirmation.
use super::*;
use dr::bios::{machine::Protection, Action as B, Mode, Monitor, State, Step, Wizard};
use std::cmp::Ordering;

fn bios(a: B) -> A {
    Act(D::Bios(a))
}

fn cap_path(folder: &str, file: &str) -> String {
    format!("{}\\{file}", folder.trim_end_matches('\\'))
}

// EZ Flash affiche la capacité du volume en Mo, sans la lettre Windows.
// Le numéro de lecteur fsN: peut changer entre deux démarrages.
fn ez_size(bytes: u64) -> String {
    let mb = bytes / (1024 * 1024);
    if mb >= 1_000_000 {
        format!(
            "{} {:03} {:03} Mo",
            mb / 1_000_000,
            mb / 1000 % 1000,
            mb % 1000
        )
    } else if mb >= 1000 {
        format!("{} {:03} Mo", mb / 1000, mb % 1000)
    } else {
        format!("{mb} Mo")
    }
}

impl Panel {
    pub(super) fn bios_page(&mut self, s: &App, b: &Monitor) {
        let w = &b.wizard;
        let idle = w.work.is_none();
        let back = [241, 55, 39, 38];
        let hot = idle && self.bind(back, bios(B::Back));
        if hot {
            self.c.rect(back, 6, CARD);
        }
        self.c
            .glyph(back, '\u{e72b}', 17, if idle { WHITE } else { FADE });
        self.c
            .text([293, 55, 390, 38], "Mise à jour du BIOS", -20, WHITE);
        if b.assisted {
            self.button(
                [747, 55, 139, 36],
                "Voir chez ASUS",
                Act(D::BiosSupport),
                false,
                idle,
            );
        }
        self.button(
            [896, 55, 148, 36],
            if b.checking() || w.searching() || w.inspecting() {
                "Vérification…"
            } else {
                "Actualiser    F5"
            },
            bios(B::Refresh),
            false,
            idle && !b.checking() && !w.searching() && !w.inspecting(),
        );

        self.c.panel([241, 103, 803, 111], 11, PC_BG, EDGE);
        self.c.panel([263, 128, 60, 61], 9, CARD, EDGE);
        self.c.glyph([263, 128, 60, 61], '\u{e950}', 29, BLUE);
        self.c.text([341, 115, 673, 30], &b.board, -19, WHITE);
        let installed = b.installed.as_deref().unwrap_or("inconnu");
        let text = match &b.state {
            State::Ready(r) => format!(
                "BIOS installé  {installed}      ·      Dernière version stable ASUS  {}",
                r.version
            ),
            State::Checking(_) => {
                format!("BIOS installé  {installed}      ·      Consultation du catalogue ASUS…")
            }
            _ => format!("BIOS installé  {installed}"),
        };
        self.c.text([342, 148, 673, 26], text, 213, BLUE);
        let (hint, color) = match &b.state {
            State::Ready(r) => {
                let status = match b.compare() {
                    Some(Ordering::Less) => "Mise à jour ASUS disponible",
                    Some(Ordering::Equal) => "BIOS à jour chez ASUS",
                    Some(Ordering::Greater) => "Version installée plus récente",
                    None => "Version locale non comparable",
                };
                (
                    format!(
                        "{status}{}",
                        r.date
                            .as_ref()
                            .map_or_else(String::new, |d| format!("   ·   Publication du {d}"))
                    ),
                    SOFT,
                )
            }
            State::Unavailable(reason) => (reason.clone(), YELLOW),
            _ => (
                "La vérification seule ne modifie aucun réglage.".into(),
                SOFT,
            ),
        };
        self.c.text(
            [342, 174, 677, 25],
            b.announcement().unwrap_or(&hint),
            14,
            color,
        );

        let automatic = if w.staged {
            "Paquet Windows prêt"
        } else if w.searching() {
            "Recherche Windows…"
        } else {
            match &w.windows {
                Some(Ok(Some(_))) => "Offre Windows trouvée",
                Some(Ok(None)) => "Aucune offre Windows",
                _ => "Windows indisponible",
            }
        };
        let assisted = |mode: Mode, subtitle| {
            if !b.assisted {
                "Modèle incompatible"
            } else if w.targets_for(mode).prepared.is_some() {
                "Prêt pour EZ Flash 3"
            } else {
                subtitle
            }
        };
        for (x, mode, name, subtitle, icon) in [
            (241, Mode::Windows, "Automatique", automatic, '\u{e895}'),
            (
                512,
                Mode::Ssd,
                "SSD interne",
                assisted(Mode::Ssd, "Sans clé USB · EZ Flash 3"),
                '\u{eda2}',
            ),
            (
                783,
                Mode::Usb,
                "Clé USB",
                assisted(Mode::Usb, "FAT16/32 · EZ Flash 3"),
                '\u{e88e}',
            ),
        ] {
            let yes = w.mode == mode;
            let rect = [x, 228, 261, 80];
            let enabled = idle && !w.staged && (mode == Mode::Windows || b.assisted);
            let hot = enabled && self.bind(rect, bios(B::Select(mode)));
            let fg = if yes {
                BLUE
            } else if enabled {
                WHITE
            } else {
                FADE
            };
            if hot {
                self.c.rect(rect, 7, CARD);
            }
            self.c.rect([x, 307, 261, 1], 0, RULE);
            if yes {
                self.c.rect([x + 130 - 3, 305, 6, 6], 1, ACCENT);
            }
            self.c.glyph([x + 8, 232, 40, 72], icon, 21, fg);
            self.c.text([x + 52, 239, 166, 28], name, -16, fg);
            self.c.text(
                [x + 52, 268, 172, 25],
                subtitle,
                13,
                if yes || enabled { SOFT } else { FADE },
            );
        }

        self.c.panel([241, 322, 803, 202], 10, PC_BG, EDGE);
        match w.mode {
            Mode::Ssd | Mode::Usb => self.bios_media(b),
            Mode::Windows => self.bios_windows(b),
        }
        self.bios_security(w);
        self.bios_footer(s, b);
    }

    fn bios_radio(&mut self, x: i32, y: i32, selected: bool) {
        self.c.panel(
            [x, y, 21, 21],
            11,
            if selected { ACCENT } else { SIDE },
            if selected { ACCENT } else { 0x797977 },
        );
        if selected {
            self.c.rect([x + 6, y + 6, 9, 9], 5, WHITE);
        }
    }

    fn bios_media(&mut self, b: &Monitor) {
        let w = &b.wizard;
        let ssd = w.mode == Mode::Ssd;
        if let Some(done) = &w.targets().prepared {
            self.c.text(
                [263, 333, 537, 31],
                if done.reused {
                    "Fichier déjà présent et vérifié"
                } else if ssd {
                    "Fichier BIOS vérifié sur le SSD"
                } else {
                    "Clé USB prête"
                },
                -19,
                MINT,
            );
            self.button(
                [850, 334, 172, 35],
                if ssd {
                    "Changer de SSD"
                } else {
                    "Changer de clé"
                },
                bios(B::Rescan),
                false,
                w.work.is_none() && !w.inspecting(),
            );
            self.c.text(
                [263, 369, 755, 24],
                cap_path(&done.drive.folder(), &done.release.cap()),
                -14,
                SOFT,
            );
            self.c.rect([264, 407, 758, 1], 0, EDGE);
            let size_hint;
            let steps = if ssd {
                size_hint = format!(
                    "Repère le volume fsN: d’environ {} et ouvre le dossier Dendro-BIOS.",
                    ez_size(done.drive.capacity)
                );
                [
                    "Au redémarrage, passe en mode avancé (F7), puis ouvre Tool et ASUS EZ Flash 3.",
                    size_hint.as_str(),
                    "Sélectionne le .CAP indiqué ci-dessus. Vérifie le modèle et la version avant de confirmer.",
                ]
            } else {
                [
                    "Laisse la clé branchée et choisis « Redémarrer dans le BIOS ».",
                    "Dans le BIOS, ouvre le mode avancé (F7), puis Tool et ASUS EZ Flash 3.",
                    "Sélectionne le fichier .CAP de la clé. Vérifie le modèle et la version avant de confirmer.",
                ]
            };
            for (i, t) in steps.iter().enumerate() {
                let y = 417 + i as i32 * 31;
                self.c
                    .text([265, y, 25, 24], format!("{}.", i + 1), -14, BLUE);
                self.c.text([295, y, 724, 24], t, 14, SOFT);
            }
            return;
        }
        self.c.text(
            [263, 333, 550, 33],
            if ssd {
                "Choisis le SSD pour ASUS EZ Flash 3"
            } else {
                "Préparer une clé USB"
            },
            -19,
            WHITE,
        );
        self.button(
            [856, 335, 166, 35],
            if w.inspecting() {
                "Détection…"
            } else if ssd {
                "Actualiser les SSD"
            } else {
                "Actualiser les clés"
            },
            bios(B::Rescan),
            false,
            w.work.is_none() && !w.inspecting(),
        );
        self.c.text(
            [264, 369, 754, 24],
            "Dendro télécharge l’archive ASUS, vérifie son empreinte et extrait uniquement le fichier .CAP.",
            14,
            SOFT,
        );
        self.bios_picker(w);
        let (hint, note) = if ssd {
            match w.drive() {
                Some(d) => {
                    let path = match b.release() {
                        Some(r) => cap_path(&d.folder(), &r.cap()),
                        None => d.folder(),
                    };
                    (
                        format!("Destination   ·   {path}"),
                        "Aucun fichier ne sera remplacé. Tu confirmeras la mise à jour dans EZ Flash 3.",
                    )
                }
                None => (
                    "Utilise un SSD NVMe interne en NTFS, non chiffré, avec au moins 34 Mo libres."
                        .into(),
                    "Si aucun SSD ne convient, tu peux choisir le mode Clé USB.",
                ),
            }
        } else {
            (
                "Utilise une clé USB avec une seule partition FAT16 ou FAT32 et au moins 34 Mo libres.".into(),
                "Aucun formatage. Les fichiers existants sont conservés.",
            )
        };
        self.c.text([264, 466, 755, 24], hint, 14, SOFT);
        self.c.text([264, 489, 755, 24], note, 14, SUB);
    }

    fn bios_picker(&mut self, w: &Wizard) {
        let ssd = w.mode == Mode::Ssd;
        let targets = w.targets();
        let choices = targets.drives.as_deref().unwrap_or_default();
        if ssd && choices.len() == 2 && !w.inspecting() {
            for (i, drive) in choices.iter().enumerate() {
                let x = 263 + 385 * i as i32;
                let rect = [x, 399, 374, 63];
                let active = targets.index == i;
                let hot = !active
                    && w.work.is_none()
                    && self.bind(rect, bios(B::Choose(if i == 0 { -1 } else { 1 })));
                self.c.panel(
                    rect,
                    9,
                    if active {
                        ACCENT_BG
                    } else if hot {
                        0x252524
                    } else {
                        CARD
                    },
                    if active {
                        ACCENT
                    } else if hot {
                        0x555551
                    } else {
                        EDGE
                    },
                );
                let fg = if active { BLUE } else { WHITE };
                self.c.glyph([x + 7, 399, 39, 63], '\u{eda2}', 19, fg);
                self.c.text([x + 49, 405, 282, 25], drive.label(), -15, fg);
                self.c.text(
                    [x + 49, 430, 282, 23],
                    format!("{} Go libres", drive.free_gb()),
                    211,
                    SOFT,
                );
                self.bios_radio(x + 338, 420, active);
            }
            return;
        }
        self.c.panel([263, 404, 759, 54], 9, CARD, EDGE);
        self.c.glyph(
            [271, 406, 42, 50],
            if ssd { '\u{eda2}' } else { '\u{e88e}' },
            19,
            if w.drive().is_some() { BLUE } else { SUB },
        );
        if let Some(d) = w.drive() {
            self.c.text(
                [319, 409, 473, 44],
                format!("{}     ·     {} Go libres", d.label(), d.free_gb()),
                -15,
                WHITE,
            );
            let n = choices.len();
            if n > 1 {
                self.c.mid(
                    [813, 411, 83, 40],
                    format!("{} / {n}", targets.index + 1),
                    14,
                    SUB,
                );
                self.button(
                    [905, 411, 46, 40],
                    "‹",
                    bios(B::Choose(-1)),
                    false,
                    w.work.is_none() && !w.inspecting(),
                );
                self.button(
                    [958, 411, 46, 40],
                    "›",
                    bios(B::Choose(1)),
                    false,
                    w.work.is_none() && !w.inspecting(),
                );
            } else {
                self.c.right(
                    [820, 409, 181, 44],
                    if ssd {
                        "SSD sélectionné"
                    } else {
                        "Clé sélectionnée"
                    },
                    -13,
                    MINT,
                );
            }
        } else {
            let msg = if w.inspecting() {
                if ssd {
                    "Détection des SSD…"
                } else {
                    "Détection des clés USB…"
                }
            } else {
                match &targets.drives {
                    Err(e) => e.as_str(),
                    _ if ssd => "Aucun SSD compatible détecté",
                    _ => "Aucune clé USB compatible détectée",
                }
            };
            self.c.text(
                [319, 409, 679, 44],
                msg,
                -15,
                if w.inspecting() { SUB } else { YELLOW },
            );
        }
    }

    fn bios_windows(&mut self, b: &Monitor) {
        let w = &b.wizard;
        let (title, note, ink) = if w.staged {
            (
                "Paquet préparé par Windows",
                "Windows tentera d’appliquer la mise à jour au prochain redémarrage.",
                MINT,
            )
        } else if w.searching() {
            (
                "Vérification du BIOS dans Windows Update",
                "Windows recherche une offre ciblant le microprogramme système de ce PC.",
                BLUE,
            )
        } else {
            match w.windows.as_ref() {
                Some(Ok(Some(p))) => ("Paquet proposé par Windows Update", p.title.as_str(), BLUE),
                Some(Ok(None)) => (
                    "Aucune offre Windows pour cette carte",
                    "Windows Update ne propose actuellement aucun paquet BIOS compatible.",
                    WHITE,
                ),
                Some(Err(e)) => ("Vérification indisponible", e.as_str(), YELLOW),
                None => (
                    "Vérification du BIOS",
                    "Actualise la recherche pour consulter Windows Update.",
                    WHITE,
                ),
            }
        };
        self.c.text([263, 333, 754, 34], title, -19, ink);
        self.c.text([264, 370, 750, 27], note, 15, SOFT);
        self.c.rect([264, 412, 756, 1], 0, EDGE);
        if w.package().is_some() || w.staged {
            self.c.text([264,423,748,26],"Windows contrôle la signature et transmet la mise à jour au BIOS lors du démarrage.",14,SOFT);
            self.c.text(
                [264, 451, 748, 26],
                if w.staged {
                    "Enregistre ton travail avant de choisir de redémarrer."
                } else {
                    "La version Windows peut différer de la référence du constructeur."
                },
                14,
                SOFT,
            );
            self.c.text(
                [264, 480, 748, 26],
                "Pendant la mise à jour, laisse le PC branché et ne l’éteins pas.",
                -14,
                YELLOW,
            );
        } else if b.assisted {
            self.c.text(
                [264, 426, 749, 26],
                "Tu peux préparer le fichier ASUS sur ton SSD ou sur une clé USB pour EZ Flash 3.",
                14,
                SOFT,
            );
            self.button(
                [263, 464, 230, 40],
                "Choisir un SSD interne",
                bios(B::Select(Mode::Ssd)),
                false,
                w.work.is_none(),
            );
        } else {
            self.c.text(
                [264, 425, 742, 26],
                "La disponibilité dépend du constructeur et du modèle de la carte mère.",
                14,
                SOFT,
            );
            self.c.text(
                [264, 454, 742, 26],
                "Les modes SSD et USB sont réservés à la TUF GAMING B850-PLUS WIFI d’ASUS.",
                14,
                SUB,
            );
        }
    }

    fn bios_security(&mut self, w: &Wizard) {
        let enabled = w.work.is_none() && !w.inspecting();
        self.c.rect([241, 620, 803, 1], 0, RULE);
        let (heading, subtitle, ink) = if w.inspecting() {
            (
                "BitLocker",
                "Lecture de la protection du lecteur système…",
                SUB,
            )
        } else {
            match w.protection {
                Protection::Off => (
                    "BitLocker du lecteur système   ·   Protection inactive",
                    "Vérifie tes sauvegardes avant de mettre à jour le BIOS.",
                    MINT,
                ),
                Protection::On if w.mode == Mode::Windows => (
                    "BitLocker du lecteur système   ·   Protection active",
                    "Garde ta clé de récupération accessible en dehors du PC.",
                    YELLOW,
                ),
                Protection::On => (
                    "BitLocker du lecteur système   ·   Protection active",
                    "Garde ta clé de récupération avant de suspendre BitLocker.",
                    YELLOW,
                ),
                Protection::Unknown => (
                    "BitLocker du lecteur système   ·   État à vérifier",
                    "Windows demande ton autorisation. Dendro ne lit aucune clé.",
                    YELLOW,
                ),
            }
        };
        self.c.glyph([256, 543, 43, 70], '\u{e72e}', 20, ink);
        self.c.text([307, 548, 464, 27], heading, -16, WHITE);
        self.c.text([307, 577, 484, 28], subtitle, 14, SOFT);
        self.button(
            [800, 559, 118, 38],
            "Contrôler",
            bios(B::Protection),
            false,
            enabled,
        );
        self.button(
            [926, 559, 95, 38],
            "Gérer",
            bios(B::Settings),
            false,
            enabled,
        );
    }

    fn bios_footer(&mut self, s: &App, b: &Monitor) {
        let w = &b.wizard;
        let step = w.step();
        let problem = s.bios_blocked(step);
        let (msg, ink) = if let Some(action) = w.work {
            (format!("{}   ·   {} s", action.label(), w.elapsed), BLUE)
        } else if let Some((info, warn)) = &w.info {
            (info.clone(), if *warn { YELLOW } else { MINT })
        } else if w.pending == Some(true)
            && matches!(step, Step::Prepare | Step::PrepareSsd)
            && problem.is_none()
        {
            (
                "Windows attend un redémarrage. La copie reste possible.".into(),
                YELLOW,
            )
        } else if w.pending == Some(true)
            && step == Step::Prepare
            && w.targets().drives.as_ref().is_ok_and(Vec::is_empty)
            && !w.inspecting()
            && b.compare() == Some(Ordering::Less)
        {
            (
                "Branche une clé FAT32. Windows attend aussi un redémarrage.".into(),
                YELLOW,
            )
        } else if let Some(reason) = problem {
            (reason.into(), SUB)
        } else {
            (
                match step {
                    Step::Prepare | Step::PrepareSsd => {
                        "Une confirmation te sera demandée avant la copie."
                    }
                    Step::Stage => "Windows prépare le paquet après ton autorisation.",
                    Step::IntoUefi | Step::OpenUefi => {
                        "Le redémarrage ouvre le BIOS. Tu lanceras EZ Flash 3."
                    }
                    Step::Restart => "Enregistre ton travail et laisse le PC branché.",
                }
                .into(),
                SOFT,
            )
        };
        self.c.panel([241, 634, 803, 107], 10, DARK, EDGE);
        let busy = w.work.is_some();
        if step.reboot() {
            // Le parcours avec fichier garde son propre contrôle et sa confirmation.
            self.c
                .text([263, 646, 482, 26], "Redémarrage du PC", -16, WHITE);
            let (a, c) = text::two_lines(&msg, 62);
            self.c.text([263, 674, 483, 24], a, 14, ink);
            self.c.text([263, 698, 483, 24], c, 14, ink);
            self.button(
                [762, 664, 260, 46],
                if busy { "En cours…" } else { step.label() },
                bios(B::Request(step)),
                true,
                problem.is_none(),
            );
            return;
        }

        // Les réglages UEFI sont accessibles indépendamment du catalogue ASUS,
        // du support choisi et de la disponibilité d’un paquet Windows Update.
        let direct = Step::OpenUefi;
        let blocked = s.bios_blocked(direct);
        let hint = if busy {
            "Attends la fin de l’opération en cours."
        } else {
            blocked.unwrap_or("Accéder aux réglages UEFI sans lancer de mise à jour.")
        };
        self.c.rect([263, 687, 759, 1], 0, EDGE);
        for (y, text, color) in [
            (640, msg.as_str(), ink),
            (693, hint, if blocked.is_some() { SUB } else { SOFT }),
        ] {
            let (a, b) = text::two_lines(text, 62);
            if b.is_empty() {
                self.c.text([263, y, 483, 42], a, 14, color);
            } else {
                self.c.text([263, y, 483, 21], a, 14, color);
                self.c.text([263, y + 21, 483, 21], b, 14, color);
            }
        }
        self.button(
            [762, 642, 260, 38],
            step.label(),
            bios(B::Request(step)),
            true,
            problem.is_none(),
        );
        self.button(
            [762, 695, 260, 38],
            direct.label(),
            bios(B::Request(direct)),
            false,
            blocked.is_none(),
        );
    }

    pub(in crate::ui) fn confirm_bios(&mut self, s: &App, step: Step) {
        let Some(b) = s.drivers.bios.as_ref() else {
            return;
        };
        let w = &b.wizard;
        self.c.panel([299, 165, 721, 430], 11, PC_BG, EDGE);
        self.c.glyph([324, 190, 43, 41], '\u{e950}', 25, BLUE);
        let (title, primary, second, body, extra) = match step {
            Step::PrepareSsd => {
                let Some(d) = w.drive().filter(|d| d.is_ssd()) else {
                    return;
                };
                let Some(r) = b.release() else { return };
                (
                    "Préparer le fichier BIOS sur ce SSD ?",
                    d.label(),
                    cap_path(&d.folder(), &r.cap()),
                    "Dendro téléchargera l’archive ASUS et vérifiera son empreinte SHA-256.",
                    "Seul le .CAP sera extrait dans Dendro-BIOS. Aucun fichier ne sera remplacé.",
                )
            }
            Step::Prepare => {
                let Some(d) = w.drive() else { return };
                let Some(r) = b.release() else { return };
                (
                    "Préparer cette clé USB ?",
                    d.label(),
                    r.cap(),
                    "Dendro téléchargera l’archive ASUS et vérifiera son empreinte SHA-256.",
                    "Seul le fichier .CAP sera copié à la racine. Aucun fichier ne sera remplacé.",
                )
            }
            Step::Stage => {
                let Some(p) = w.package() else { return };
                (
                    "Autoriser la préparation par Windows ?",
                    p.provider.clone(),
                    p.title.clone(),
                    "Windows vérifiera la signature et préparera uniquement ce paquet BIOS.",
                    "Une fois prêt, il s’appliquera au prochain redémarrage, même hors de Dendro.",
                )
            }
            Step::OpenUefi => (
                "Redémarrer dans le BIOS ?",
                b.board.clone(),
                "Accès direct aux réglages UEFI".to_owned(),
                "Enregistre ton travail et ferme tes applications avant de continuer.",
                "Dendro vérifiera BitLocker, puis demandera à Windows de redémarrer le PC.",
            ),
            Step::IntoUefi => {
                let Some(p) = &w.targets().prepared else {
                    return;
                };
                (
                    "Redémarrer dans le BIOS ?",
                    if p.drive.is_ssd() {
                        format!(
                            "{}   ·   EZ Flash ≈ {}",
                            p.drive.label(),
                            ez_size(p.drive.capacity)
                        )
                    } else {
                        p.drive.label()
                    },
                    cap_path(&p.drive.folder(), &p.release.cap()),
                    "Enregistre ton travail. Le PC redémarrera dès ton autorisation Windows.",
                    if p.drive.is_ssd() {
                        "F7 → Tool → ASUS EZ Flash 3. Repère le SSD par sa taille et ouvre Dendro-BIOS."
                    } else {
                        "Laisse la clé branchée. Dans Tool, ouvre ASUS EZ Flash 3 et sélectionne le .CAP."
                    },
                )
            }
            Step::Restart => (
                "Redémarrer et mettre à jour le BIOS ?",
                b.board.clone(),
                "Paquet préparé par Windows Update".to_owned(),
                "Enregistre ton travail. Le PC redémarrera dès ton autorisation Windows.",
                "Le BIOS pourra être mis à jour avant le retour sous Windows.",
            ),
        };
        self.c.text([379, 189, 606, 41], title, -23, WHITE);
        self.c.panel([329, 248, 662, 75], 10, 0x101e30, 0x213a59);
        self.c.text([348, 257, 622, 26], primary, -16, BLUE);
        self.c.text([348, 285, 622, 24], second, 14, SOFT);
        self.c.text([331, 346, 657, 26], body, 15, SOFT);
        self.c.text([331, 377, 657, 26], extra, 15, SOFT);
        let reminder = match step {
            Step::Prepare | Step::PrepareSsd => {
                "La copie ne modifie pas le BIOS et ne redémarre pas le PC."
            }
            Step::OpenUefi => {
                "Aucun fichier BIOS ne sera sélectionné et Dendro ne lancera pas de mise à jour."
            }
            _ => "Sauvegarde tes données et garde ta clé de récupération BitLocker accessible.",
        };
        self.c.text([331, 418, 657, 25], reminder, 15, WHITE);
        self.c.text(
            [331, 449, 657, 25],
            match step {
                Step::Prepare => "Ne retire pas la clé pendant la copie.",
                Step::PrepareSsd => {
                    "Tu confirmeras le redémarrage, puis la mise à jour dans EZ Flash 3."
                }
                Step::OpenUefi => "Le PC redémarrera dès que tu auras donné ton accord à Windows.",
                _ => "Ne coupe jamais l’alimentation pendant la mise à jour du BIOS.",
            },
            -15,
            YELLOW,
        );
        self.c.rect([330, 505, 658, 1], 0, EDGE);
        self.button([330, 525, 129, 44], "Annuler", A::Cancel, false, true);
        self.button(
            [725, 525, 263, 44],
            step.label(),
            A::Confirm,
            true,
            s.bios_blocked(step).is_none(),
        );
    }
}

#[test]
fn bios_media_hints_distinguish_ssd_folder_from_usb_root_and_show_volume_size() {
    assert_eq!(
        cap_path(r"D:\Dendro-BIOS", "ASUS.CAP"),
        r"D:\Dendro-BIOS\ASUS.CAP"
    );
    assert_eq!(cap_path(r"E:\", "ASUS.CAP"), r"E:\ASUS.CAP");
    assert_eq!(ez_size(953_853 * 1024 * 1024), "953 853 Mo");
    assert_eq!(ez_size(1_906_523 * 1024 * 1024), "1 906 523 Mo");
}
