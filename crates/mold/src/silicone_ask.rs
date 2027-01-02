//! What the user says about a silicone mold and its two pours (CamCraftLabs#961): the silicone
//! and its backing, the values that a data sheet does not give, and how the mold is poured. The
//! silicone check (`silicone_check`) reads it; every other process leaves it alone.
//! Provenance: our own form; the default layer over the part is the 0.5 in of the Mold Star
//! bulletin (processes.json, `resin-silicone`, `mold_wall`).

use crate::catalog::{t, tr};
use machinability::geom::V;
use serde::{Deserialize, Serialize};

/// The values of one liquid that the user types. Each goes before the value of the table.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Typed {
    /// Mixed viscosity, cP.
    pub viscosity_cp: Option<f64>,
    pub pot_life_min: Option<f64>,
    pub density_g_cm3: Option<f64>,
    /// The net weight and the volume of a label. They give the density when no other is known.
    pub net_weight_g: Option<f64>,
    pub net_volume_ml: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SiliconeAsk {
    /// The silicone that lies on the master, by its id in materials.json. None: the user's own.
    pub silicone: Option<String>,
    /// The softer silicone behind a face coat, when the mold has two layers.
    pub backing: Option<String>,
    /// The typed values of the silicone, and of the material that is cast in the mold.
    pub typed: Typed,
    pub cast: Typed,
    /// Elongation at break in per cent and stress at 100 % stretch in psi, typed.
    pub elongation_pct: Option<f64>,
    pub modulus_psi: Option<f64>,
    pub backing_elongation_pct: Option<f64>,
    /// What a look at the mold that stands built beside the part found (the plugin's check-mold).
    /// The check of the part takes these findings into its own, so its rating counts them.
    #[serde(skip)]
    pub built: Vec<findings::Finding>,
    /// Why that look could not be made, when it could not: the check of the part is then not whole.
    #[serde(skip)]
    pub built_refused: Option<String>,
    /// Pressure above the atmosphere while the liquids set, bar.
    pub pressure_bar: Option<f64>,
    /// The pressure that is left in a vacuum chamber, mbar, and how long it is held, min.
    pub vacuum_mbar: Option<f64>,
    pub vacuum_min: Option<f64>,
    /// True when the vacuum is drawn on the poured box, not on the cup before the pour.
    pub vacuum_in_box: bool,
    pub vibration: bool,
    /// Room temperature, C. The values of a data sheet are for about 23 C.
    pub room_c: Option<f64>,
    /// The silicone over the highest point of the master, mm. None: 12.7 mm.
    pub over_mm: Option<f64>,
    /// The inside height of the mold box, mm, for the room that a vacuum needs.
    pub box_mm: Option<f64>,
    /// True when the master stands on a board while the silicone is poured.
    pub board: bool,
    /// The way up while the mold is filled, chosen apart from the way up of the silicone pour.
    pub fill: Fill,
    /// True when the trapped air is also worked out with each of the six axes up, to choose the
    /// way up. The findings stay those of the pull.
    pub all_directions: bool,
    /// True when the silicone carries filler, such as recycled silicone or a powder. Its viscosity
    /// and its elongation at break are then not those of the data sheet, so no bubble size is
    /// given for it and the fresh silicone's elongation is said to be more than it can reach.
    pub silicone_filled: bool,
    /// The inside length and width of the mold box, mm, for the amount of silicone.
    pub box_length_mm: Option<f64>,
    pub box_width_mm: Option<f64>,
}

/// The way up while the mold is filled with what is cast.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum Fill {
    /// The mold is turned over after the silicone pour, so that its opening is on top.
    #[default]
    Turned,
    /// The same way up as the silicone was poured.
    Same,
    /// A way of its own.
    Up(V),
}

impl Fill {
    /// Reads `turned`, `same` or a direction as the pull is given (`+x`, `0,1,0`).
    pub fn read(text: &str) -> Result<Self, String> {
        match text.trim().to_ascii_lowercase().as_str() {
            "" | "turned" => Ok(Fill::Turned),
            "same" => Ok(Fill::Same),
            way => crate::settings::parse_pull(way).map(Fill::Up),
        }
    }

    /// The way up of the filling for a silicone that was poured with `silicone_up` up. A zero
    /// stays 0.0, and not -0.0.
    pub fn up(self, silicone_up: V) -> V {
        match self {
            Fill::Turned => silicone_up.map(|x| -x + 0.0),
            Fill::Same => silicone_up,
            Fill::Up(v) => v,
        }
    }
}

impl Default for SiliconeAsk {
    fn default() -> Self {
        SiliconeAsk {
            silicone: None,
            backing: None,
            built: Vec::new(),
            built_refused: None,
            typed: Typed::default(),
            cast: Typed::default(),
            elongation_pct: None,
            modulus_psi: None,
            backing_elongation_pct: None,
            pressure_bar: None,
            vacuum_mbar: None,
            vacuum_min: None,
            vacuum_in_box: false,
            vibration: false,
            room_c: None,
            over_mm: None,
            box_mm: None,
            board: true,
            fill: Fill::Turned,
            all_directions: false,
            silicone_filled: false,
            box_length_mm: None,
            box_width_mm: None,
        }
    }
}

fn positive(x: Option<f64>, what: &'static str) -> Result<(), String> {
    match x {
        Some(x) if !(x.is_finite() && x > 0.0) => {
            Err(tr!("silicone.check.positive", what = t(what)))
        }
        _ => Ok(()),
    }
}

impl SiliconeAsk {
    /// Refuses the options of a silicone mold for another process, where they would be ignored.
    pub fn only_for(&self, process: &str) -> Result<(), String> {
        let given = self.silicone.is_some() || self.backing.is_some() || self.all_directions;
        if given && !crate::silicone_check::is_silicone_check(process) {
            return Err(crate::catalog::tr!(
                "cli.check.silicone_only",
                process = process
            ));
        }
        Ok(())
    }

    /// True when the mold has two layers: a backing of the table, or one of the user's own.
    pub fn layered(&self) -> bool {
        self.backing.is_some() || self.backing_elongation_pct.is_some()
    }

    /// The same with the ids as the table has them: trimmed and in lower case.
    pub fn normal(&self) -> SiliconeAsk {
        let id = |x: &Option<String>| x.as_ref().map(|x| x.trim().to_ascii_lowercase());
        SiliconeAsk {
            silicone: id(&self.silicone),
            backing: id(&self.backing),
            ..self.clone()
        }
    }

    /// The same without the vacuum: what is cast has nothing over it, and the vacuum of the cup
    /// is the silicone's.
    pub fn no_cup(&self) -> SiliconeAsk {
        SiliconeAsk {
            vacuum_mbar: None,
            vacuum_min: None,
            ..self.clone()
        }
    }

    /// Refuses a typed value that is no number above 0, by the name of its field.
    pub fn validate(&self) -> Result<(), String> {
        let ask = self;
        for (x, what) in [
            (ask.typed.viscosity_cp, "silicone.check.value.viscosity"),
            (ask.typed.pot_life_min, "silicone.check.value.pot_life"),
            (ask.typed.density_g_cm3, "silicone.check.value.density"),
            (ask.typed.net_weight_g, "silicone.check.value.weight"),
            (ask.typed.net_volume_ml, "silicone.check.value.volume"),
            (ask.cast.viscosity_cp, "silicone.check.value.viscosity"),
            (ask.cast.pot_life_min, "silicone.check.value.pot_life"),
            (ask.cast.density_g_cm3, "silicone.check.value.density"),
            (ask.elongation_pct, "silicone.check.value.elongation"),
            (ask.modulus_psi, "silicone.check.value.modulus"),
            (
                ask.backing_elongation_pct,
                "silicone.check.value.elongation",
            ),
            (ask.vacuum_min, "silicone.check.value.vacuum_time"),
            (ask.over_mm, "silicone.check.value.over"),
            (ask.box_mm, "silicone.check.value.box"),
            (ask.box_length_mm, "silicone.check.value.box_length"),
            (ask.box_width_mm, "silicone.check.value.box_width"),
        ] {
            positive(x, what)?;
        }
        if ask
            .pressure_bar
            .is_some_and(|bar| !(bar.is_finite() && bar >= 0.0))
        {
            return Err(t("cli.air.pressure").into());
        }
        if ask.vacuum_mbar.is_some() != ask.vacuum_min.is_some() && !ask.vacuum_in_box {
            return Err(t("silicone.check.vacuum.both").into());
        }
        let most = crate::air::ATMOSPHERE_BAR * 1000.0;
        if ask
            .vacuum_mbar
            .is_some_and(|mbar| !(mbar > 0.0 && mbar <= most))
        {
            return Err(t("silicone.check.vacuum.range").into());
        }
        Ok(())
    }
}
