use serde_json::Value;

pub const SEAM_LINE: &str = "Seam line";
pub const CUTTING_LINE: &str = "Cutting line";
pub const MARKS: &str = "Alignment marks";
pub const NUMBER_CIRCLE: &str = "Number circle";

/// The names of a strip and its parts.
pub struct Strip {
    pub group: &'static str,
    pub seam: &'static str,
    pub cut: &'static str,
    pub notches: &'static str,
}

/// A split gusset has two strips.
pub const STRIPS: [Strip; 2] = [
    Strip {
        group: "Gusset",
        seam: "Gusset seam",
        cut: "Gusset cut",
        notches: "Gusset notches",
    },
    Strip {
        group: "Gusset 2",
        seam: "Gusset seam 2",
        cut: "Gusset cut 2",
        notches: "Gusset notches 2",
    },
];

/// What an object drawn by an earlier command is for.
pub enum Role {
    Seam(Option<&'static Strip>),
    Cut,
    Marks,
    /// Numbers and notches, which Seam Allowance does not draw again.
    Guide,
}

pub fn role(object: &Value) -> Option<Role> {
    match object["name"].as_str()? {
        SEAM_LINE => Some(Role::Seam(None)),
        CUTTING_LINE => Some(Role::Cut),
        MARKS => Some(Role::Marks),
        NUMBER_CIRCLE => Some(Role::Guide),
        name => STRIPS.iter().find_map(|strip| {
            if name == strip.seam {
                Some(Role::Seam(Some(strip)))
            } else if name == strip.cut {
                Some(Role::Cut)
            } else if name == strip.notches {
                Some(Role::Guide)
            } else {
                None
            }
        }),
    }
}
