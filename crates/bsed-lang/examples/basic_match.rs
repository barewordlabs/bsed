use bsed_lang::{PatternLibrary, find_matches, syntax::parse_rule};

fn main() -> Result<(), bsed_lang::BsedError> {
    let rule = parse_rule("opcode=<90> => opcode")?;
    let matches = find_matches(&rule, &PatternLibrary::new(), &[0x90, 0xcc, 0x90], 0, 3)?;
    assert_eq!(matches.len(), 2);
    Ok(())
}
