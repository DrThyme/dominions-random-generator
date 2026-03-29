use crate::model::Assignment;

/// Formats assignments as Discord-friendly markdown.
/// If `single_era` is true, era suffixes are omitted from nation names.
pub fn format_assignments(assignments: &[Assignment], single_era: bool) -> String {
    let mut output = String::from("## Dom6 Random Nations\n");

    for assignment in assignments {
        output.push_str(&format!("\n**{}**\n", assignment.player));
        for nation in &assignment.nations {
            if single_era {
                output.push_str(&format!("- {}\n", nation.name));
            } else {
                output.push_str(&format!("- {} ({})\n", nation.name, nation.era));
            }
        }
    }

    output
}
