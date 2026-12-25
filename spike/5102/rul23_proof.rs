// AET-WO-5102: the one-off proof that the ratchet's hand matcher equals
// `rg -i -e "$TOK"` line for line. Copied to crates/aethelgard-ir/tests/,
// run once, removed (spike/5102/proof.sh); never committed as a target.
mod rul23;

#[test]
fn dump_token_lines() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut out = String::new();
    for p in rul23::sources(&root) {
        let text = std::fs::read_to_string(root.join(&p)).unwrap();
        for (i, l) in text.split('\n').enumerate() {
            if rul23::holds_token(l) {
                out.push_str(&format!("{p}:{}\n", i + 1));
            }
        }
    }
    std::fs::write(std::env::var("AET_RUL23_DUMP").unwrap(), out).unwrap();
}
