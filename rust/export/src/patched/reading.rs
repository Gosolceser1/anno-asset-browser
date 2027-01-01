//! Which version of the game an archive of Anno 117 seems to be from, by the number in its name.
//!
//! Nothing in the archive says so: it is a reading, and the page calls it that. Checked by hand against what the studio
//! published: ANNO117-01-CONTAINER.md, 8.1.

/// The number of a patch of Anno 117 stands behind this; Anno 1800 counts its archives, and no version is in the name.
const BEFORE: &str = "patchfiles_";

/// `zz_patchfiles_302.rda`: "3.0.2"; `zz_patchfiles_150.rda`: "1.5". None: the name has no such number.
pub(super) fn version(archive: &str) -> Option<String> {
    let name = archive.to_lowercase();
    let number = name.strip_suffix(".rda")?.split_once(BEFORE)?.1;
    let [large, middle, small] = number.as_bytes() else { return None };
    if ![large, middle, small].iter().all(|own| own.is_ascii_digit()) {
        return None;
    }
    let [large, middle, small] = [large, middle, small].map(|own| char::from(*own));
    Some(if small == '0' {
        format!("{large}.{middle}")
    } else {
        format!("{large}.{middle}.{small}")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_number_of_a_patch_reads_as_a_version() {
        let all = ["zz_patchfiles_150.rda", "zz_patchfiles_161.rda", "ZZ_PatchFiles_300.RDA"];
        assert_eq!(all.map(|own| version(own).unwrap()), ["1.5", "1.6.1", "3.0"]);
        for own in ["data33.rda", "config.rda", "zz_patchfiles_1000.rda", "zz_patchfiles_3a0.rda"] {
            assert_eq!(version(own), None, "{own}");
        }
    }
}
