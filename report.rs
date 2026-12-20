use crate::align::{Alignment, Reason};
use std::fmt::Write;

pub fn status(result: &Alignment) -> &'static str {
    let n = result.pairs.len();
    if n == 0 {
        "unresolved"
    } else if n == result.left.len() && n == result.right.len() {
        "complete"
    } else {
        "partial"
    }
}

fn gaps(out: &mut String, reasons: &[Reason]) {
    let mut separator = "";
    out.push('[');
    for (i, &r) in reasons.iter().enumerate() {
        if r != Reason::Matched {
            write!(out, r#"{separator}[{i},"{}"]"#, r.label()).unwrap();
            separator = ",";
        }
    }
    out.push(']');
}

// Only integers and fixed labels are emitted. Paths and file metadata stay local.
pub fn json(
    result: &Alignment,
    opts: &crate::Options,
    lc: &crate::timing::Timing,
    rc: &crate::timing::Timing,
) -> String {
    let mode = if !opts.refine {
        "hash-only"
    } else if opts.global {
        "global"
    } else {
        "tracking"
    };
    let bounds = if opts.global {
        String::new()
    } else {
        format!(r#","window":{},"search":{}"#, opts.radius, opts.search)
    };
    let mut out=format!(
        concat!(
            "{{\n  \"format\": \"framealign/1\",\n  \"status\": \"{}\",\n",
            "  \"left_count\": {},\n  \"right_count\": {},\n  \"matched_count\": {},\n",
            "  \"settings\": {{\"mode\":\"{}\",\"max_distance\":{},\"margin\":{},\"refine\":{}{} }},\n",
            "  \"left_timing\": {},\n  \"right_timing\": {},\n  \"pairs\": ["
        ),status(result),result.left.len(),result.right.len(),result.pairs.len(),mode,opts.distance,opts.margin,opts.refine,bounds,lc.json(result.left.len()),rc.json(result.right.len()));
    let mut sep = "";
    for &(a, b, d) in &result.pairs {
        write!(out, "{sep}[{a},{b},{d}]").unwrap();
        sep = ",";
    }
    write!(
        out,
        "],\n  \"resolved_left\": {:?},\n  \"left_gaps\": ",
        result.resolved_left
    )
    .unwrap();
    gaps(&mut out, &result.left);
    out.push_str(",\n  \"right_gaps\": ");
    gaps(&mut out, &result.right);
    out.push_str("\n}\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::align::align;
    #[test]
    fn reports_indices_and_reasons_without_guessing_edits() {
        let a = align(&[Some(3), None, Some(31)], &[Some(3), Some(31)], 0, 1);
        assert_eq!(status(&a), "partial");
        let crate::Action::Run(opt) = crate::parse(["a".into(), "b".into()]).unwrap() else {
            panic!()
        };
        let s = json(&a, &opt, &Default::default(), &Default::default());
        assert!(s.contains(r#""pairs": [[0,0,0],[2,1,0]]"#));
        assert!(s.contains(r#""left_gaps": [[1,"flat"]]"#));
        assert!(s.contains(r#""right_gaps": []"#));
        assert_eq!(status(&align(&[None], &[None], 0, 1)), "unresolved");
        assert_eq!(status(&align(&[Some(1)], &[Some(1)], 0, 1)), "complete");
    }
}
