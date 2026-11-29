use vaver::verilog::*;

#[test]
fn verilog_lex_null_test() {
    let text = "";
    let tokens: Vec<Token> = Lexer::new(text).collect();
    assert_eq!(tokens, vec![]);
}
