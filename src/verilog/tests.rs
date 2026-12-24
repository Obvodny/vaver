use super::*;
use TokenKind::*;

fn test_lex<'a>(text: &str, expects: impl IntoIterator<Item = (TokenKind, &'a str)>) {
    let tokens: Vec<Token> = Lexer::new(text).collect();

    let mut pos = 0usize;
    let mut sanity: Vec<&str> = Vec::new();
    let expects: Vec<Token> = expects
        .into_iter()
        .map(|(kind, frag)| {
            let start = pos;
            pos = pos + frag.len();
            let span = start..pos;
            sanity.push(frag);
            Token { kind, span }
        })
        .collect();

    assert_eq!(
        sanity.concat(),
        text,
        "concatenated expects fragments do not match input text"
    );

    let diverge = tokens
        .iter()
        .zip(expects.iter())
        .position(|(a, b)| a != b)
        .unwrap_or(tokens.len().min(expects.len()));

    assert!(
        diverge == tokens.len() && diverge == expects.len(),
        "tokens diverge at index {}\n  got:    {:?}\n  expect: {:?}\n  lengths: got {}, expect {}",
        diverge,
        tokens.get(diverge),
        expects.get(diverge),
        tokens.len(),
        expects.len(),
    );
}

#[test]
fn lex_null() {
    test_lex("", []);
}

#[test]
fn lex_newline() {
    test_lex("\n", [(Newline, "\n")]);
}

#[test]
fn lex_escaped_newline() {
    test_lex("\\\n", [(EscapedNewline, "\\\n")]);
}

#[test]
fn lex_newline_mix_escaped_newline() {
    test_lex(
        "\n\\\n\n",
        [(Newline, "\n"), (EscapedNewline, "\\\n"), (Newline, "\n")],
    );
}

#[test]
fn lex_escaped_newline_mix_newline() {
    test_lex(
        "\\\n\n\\\n",
        [
            (EscapedNewline, "\\\n"),
            (Newline, "\n"),
            (EscapedNewline, "\\\n"),
        ],
    );
}

#[test]
fn lex_space() {
    test_lex(" \t", [(Space, " \t")]);
}

#[test]
fn lex_space_newline_escaped_newline() {
    test_lex(
        " \t \n    \\\n\t\t\t",
        [
            (Space, " \t "),
            (Newline, "\n"),
            (Space, "    "),
            (EscapedNewline, "\\\n"),
            (Space, "\t\t\t"),
        ],
    );
}

#[test]
fn lex_oneline_comment() {
    let text = concat![
        "// test for oneline comments\n",
        "//\n",
        "    // comment in line\n",
        "    \\\n",
        "    // comment in macro\\\n",
        "    //\\\n",
        "\n",
        "// comment finished by EOF"
    ];
    test_lex(
        text,
        [
            (OnelineComment, "// test for oneline comments"),
            (Newline, "\n"),
            (OnelineComment, "//"),
            (Newline, "\n"),
            (Space, "    "),
            (OnelineComment, "// comment in line"),
            (Newline, "\n"),
            (Space, "    "),
            (EscapedNewline, "\\\n"),
            (Space, "    "),
            (OnelineComment, "// comment in macro"),
            (EscapedNewline, "\\\n"),
            (Space, "    "),
            (OnelineComment, "//"),
            (EscapedNewline, "\\\n"),
            (Newline, "\n"),
            (OnelineComment, "// comment finished by EOF"),
        ],
    );
}

#[test]
fn lex_block_comment() {
    let text = concat![
        "/* test for block comments */\n",
        "/**/// side by side\n",
        "    /* this has two\n",
        "    lines****/\\\n",
        "    // no nested /* comments */\n",
        "    /* no nested // comments */\n",
        "    /* no nested /* comments */\n",
        "    /* also no \\\n",
        "  **///\n",
        "/* unfinished block comment\n",
    ];
    test_lex(
        text,
        [
            (BlockComment, "/* test for block comments */"),
            (Newline, "\n"),
            (BlockComment, "/**/"),
            (OnelineComment, "// side by side"),
            (Newline, "\n"),
            (Space, "    "),
            (BlockComment, "/* this has two\n    lines****/"),
            (EscapedNewline, "\\\n"),
            (Space, "    "),
            (OnelineComment, "// no nested /* comments */"),
            (Newline, "\n"),
            (Space, "    "),
            (BlockComment, "/* no nested // comments */"),
            (Newline, "\n"),
            (Space, "    "),
            (BlockComment, "/* no nested /* comments */"),
            (Newline, "\n"),
            (Space, "    "),
            (BlockComment, "/* also no \\\n  **/"),
            (OnelineComment, "//"),
            (Newline, "\n"),
            (UnfinishedBlockComment, "/* unfinished block comment\n"),
        ],
    );
}

#[test]
fn lex_string() {
    let text = concat![
        "// test for string\n",
        "    \"String\"\n",
        "    \"String with \\t\\n\\\" escape\"\n",
        "    \"String\"\"\"\" String with\n",
        "    multiple lines\"\n",
        "\" accept unknown escape \\w \"\n",
        "    \" Unfinished string",
    ];
    test_lex(
        text,
        [
            (OnelineComment, "// test for string"),
            (Newline, "\n"),
            (Space, "    "),
            (StringLiteral, "\"String\""),
            (Newline, "\n"),
            (Space, "    "),
            (StringLiteral, "\"String with \\t\\n\\\" escape\""),
            (Newline, "\n"),
            (Space, "    "),
            (StringLiteral, "\"String\""),
            (StringLiteral, "\"\""),
            (StringLiteral, "\" String with\n    multiple lines\""),
            (Newline, "\n"),
            (StringLiteral, "\" accept unknown escape \\w \""),
            (Newline, "\n"),
            (Space, "    "),
            (UnfinishedString, "\" Unfinished string"),
        ],
    )
}

#[test]
fn lex_simple_identifier() {
    let text = concat![
        "busa_index\n",
        "    shiftreg_a T _\n",
        "n$657 _bus3\n",
        "    汉语_标识符$$$__$utf8",
    ];
    test_lex(
        text,
        [
            (SimpleIdentifier, "busa_index"),
            (Newline, "\n"),
            (Space, "    "),
            (SimpleIdentifier, "shiftreg_a"),
            (Space, " "),
            (SimpleIdentifier, "T"),
            (Space, " "),
            (SimpleIdentifier, "_"),
            (Newline, "\n"),
            (SimpleIdentifier, "n$657"),
            (Space, " "),
            (SimpleIdentifier, "_bus3"),
            (Newline, "\n"),
            (Space, "    "),
            (SimpleIdentifier, "汉语_标识符$$$__$utf8"),
        ],
    )
}

#[test]
fn lex_escaped_identifier() {
    let text = concat![
        "\\busa+index\n",
        "    \\-clock \\module\n",
        "\\***error-condition***\n",
        "    \\线网1/\\线网2\t\\\\{a,b}\n",
        " \\ \n",
        "\\a*(b+c)",
    ];
    test_lex(
        text,
        [
            (EscapedIdentifier, "\\busa+index"),
            (Newline, "\n"),
            (Space, "    "),
            (EscapedIdentifier, "\\-clock"),
            (Space, " "),
            (EscapedIdentifier, "\\module"),
            (Newline, "\n"),
            (EscapedIdentifier, "\\***error-condition***"),
            (Newline, "\n"),
            (Space, "    "),
            (EscapedIdentifier, "\\线网1/\\线网2"),
            (Space, "\t"),
            (EscapedIdentifier, "\\\\{a,b}"),
            (Newline, "\n"),
            (Space, " "),
            (EmptyEscape, "\\"),
            (Space, " "),
            (Newline, "\n"),
            (EscapedIdentifier, "\\a*(b+c)"),
        ],
    )
}

#[test]
fn lex_keywords() {
    test_lex("always", [(Kw(Keyword::Always), "always")]);
    test_lex("alwaysa", [(SimpleIdentifier, "alwaysa")]);
    test_lex("Always", [(SimpleIdentifier, "Always")]);
    test_lex("\\always", [(EscapedIdentifier, "\\always")]);
}

#[test]
fn lex_simple_decimal_number() {
    test_lex(
        "1234 0 45678",
        [
            (SimpleDecimalNumber, "1234"),
            (Space, " "),
            (SimpleDecimalNumber, "0"),
            (Space, " "),
            (SimpleDecimalNumber, "45678"),
        ],
    );
}

#[test]
fn lex_equal_semicolon() {
    test_lex(
        "a = b;",
        [
            (SimpleIdentifier, "a"),
            (Space, " "),
            (Equal, "="),
            (Space, " "),
            (SimpleIdentifier, "b"),
            (Semicolon, ";"),
        ],
    );
}

#[test]
fn lex_parens() {
    test_lex("(", [(LeftParen, "(")]);
    test_lex(")", [(RightParen, ")")]);
    test_lex(
        "counter (a( ))",
        [
            (SimpleIdentifier, "counter"),
            (Space, " "),
            (LeftParen, "("),
            (SimpleIdentifier, "a"),
            (LeftParen, "("),
            (Space, " "),
            (RightParen, ")"),
            (RightParen, ")"),
        ],
    );
}

#[test]
fn lex_comma() {
    test_lex(",", [(Comma, ",")]);
    test_lex(
        "(a, b)",
        [
            (LeftParen, "("),
            (SimpleIdentifier, "a"),
            (Comma, ","),
            (Space, " "),
            (SimpleIdentifier, "b"),
            (RightParen, ")"),
        ],
    );
}

#[test]
fn lex_brackets() {
    test_lex("[", [(LeftBracket, "[")]);
    test_lex("]", [(RightBracket, "]")]);
    test_lex(
        "reg [a]",
        [
            (Kw(Keyword::Reg), "reg"),
            (Space, " "),
            (LeftBracket, "["),
            (SimpleIdentifier, "a"),
            (RightBracket, "]"),
        ],
    );
}

#[test]
fn lex_colon() {
    test_lex(":", [(Colon, ":")]);
    test_lex(
        "reg [3:0] cnt;",
        [
            (Kw(Keyword::Reg), "reg"),
            (Space, " "),
            (LeftBracket, "["),
            (SimpleDecimalNumber, "3"),
            (Colon, ":"),
            (SimpleDecimalNumber, "0"),
            (RightBracket, "]"),
            (Space, " "),
            (SimpleIdentifier, "cnt"),
            (Semicolon, ";"),
        ],
    );
}

#[test]
fn lex_bang() {
    test_lex("!", [(Bang, "!")]);
    test_lex(
        "if (!rst_n)",
        [
            (Kw(Keyword::If), "if"),
            (Space, " "),
            (LeftParen, "("),
            (Bang, "!"),
            (SimpleIdentifier, "rst_n"),
            (RightParen, ")"),
        ],
    );
}

#[test]
fn lex_comparison_operators() {
    test_lex("!=", [(NotEqual, "!=")]);
    test_lex("<", [(Less, "<")]);
    test_lex(">", [(Greater, ">")]);
    test_lex(">=", [(GreaterEqual, ">=")]);
    test_lex("==", [(EqEqual, "==")]);
    test_lex(
        "a != b",
        [
            (SimpleIdentifier, "a"),
            (Space, " "),
            (NotEqual, "!="),
            (Space, " "),
            (SimpleIdentifier, "b"),
        ],
    );
    test_lex(
        "a <= b",
        [
            (SimpleIdentifier, "a"),
            (Space, " "),
            (LessEqual, "<="),
            (Space, " "),
            (SimpleIdentifier, "b"),
        ],
    );
    test_lex(
        "cnt <= 0;",
        [
            (SimpleIdentifier, "cnt"),
            (Space, " "),
            (LessEqual, "<="),
            (Space, " "),
            (SimpleDecimalNumber, "0"),
            (Semicolon, ";"),
        ],
    );
}

#[test]
fn lex_dot() {
    test_lex(".", [(Dot, ".")]);
    test_lex(
        ".clk(clk)",
        [
            (Dot, "."),
            (SimpleIdentifier, "clk"),
            (LeftParen, "("),
            (SimpleIdentifier, "clk"),
            (RightParen, ")"),
        ],
    );
}

#[test]
fn lex_pound() {
    test_lex("#", [(Pound, "#")]);
    test_lex(
        "#10;",
        [(Pound, "#"), (SimpleDecimalNumber, "10"), (Semicolon, ";")],
    );
    test_lex(
        "#6 rst_n = 0;",
        [
            (Pound, "#"),
            (SimpleDecimalNumber, "6"),
            (Space, " "),
            (SimpleIdentifier, "rst_n"),
            (Space, " "),
            (Equal, "="),
            (Space, " "),
            (SimpleDecimalNumber, "0"),
            (Semicolon, ";"),
        ],
    );
}

#[test]
fn lex_tilde() {
    test_lex("~", [(Tilde, "~")]);
    test_lex(
        "always #5 clk = ~clk;",
        [
            (Kw(Keyword::Always), "always"),
            (Space, " "),
            (Pound, "#"),
            (SimpleDecimalNumber, "5"),
            (Space, " "),
            (SimpleIdentifier, "clk"),
            (Space, " "),
            (Equal, "="),
            (Space, " "),
            (Tilde, "~"),
            (SimpleIdentifier, "clk"),
            (Semicolon, ";"),
        ],
    );
}

#[test]
fn lex_plus() {
    test_lex("+", [(Plus, "+")]);
    test_lex(
        "cnt <= cnt + 1;",
        [
            (SimpleIdentifier, "cnt"),
            (Space, " "),
            (LessEqual, "<="),
            (Space, " "),
            (SimpleIdentifier, "cnt"),
            (Space, " "),
            (Plus, "+"),
            (Space, " "),
            (SimpleDecimalNumber, "1"),
            (Semicolon, ";"),
        ],
    );
}

#[test]
fn lex_at() {
    test_lex("@", [(At, "@")]);
    test_lex(
        "@(posedge clk)",
        [
            (At, "@"),
            (LeftParen, "("),
            (Kw(Keyword::Posedge), "posedge"),
            (Space, " "),
            (SimpleIdentifier, "clk"),
            (RightParen, ")"),
        ],
    );
}

#[test]
fn lex_slash() {
    let text = concat!["`timescale 1ns / 1ps\n", "assign a = b / 2;\n",];
    test_lex(
        text,
        [
            (Cd(CompilerDirective::Timescale), "`timescale"),
            (Space, " "),
            (SimpleDecimalNumber, "1"),
            (SimpleIdentifier, "ns"),
            (Space, " "),
            (Slash, "/"),
            (Space, " "),
            (SimpleDecimalNumber, "1"),
            (SimpleIdentifier, "ps"),
            (Newline, "\n"),
            (Kw(Keyword::Assign), "assign"),
            (Space, " "),
            (SimpleIdentifier, "a"),
            (Space, " "),
            (Equal, "="),
            (Space, " "),
            (SimpleIdentifier, "b"),
            (Space, " "),
            (Slash, "/"),
            (Space, " "),
            (SimpleDecimalNumber, "2"),
            (Semicolon, ";"),
            (Newline, "\n"),
        ],
    );
}

#[test]
fn lex_unfinished_escape() {
    test_lex("\\", [(UnfinishedEscape, "\\")]);
}

#[test]
fn keywords_table_is_in_sync() {
    let keywords: Vec<&str> = include_str!("tests/keywords.txt")
        .lines()
        .filter(|l| !l.is_empty())
        .collect();
    assert_eq!(keywords.len(), 124);
    for kw in keywords {
        assert!(
            match_keyword(kw).is_some(),
            "keyword `{kw}` missing from match_keyword"
        );
    }
}

#[test]
fn lex_system_procedures() {
    test_lex("$display", [(Sp(SystemProcedure::Display), "$display")]);
    test_lex(
        "$async$and$array",
        [(Sp(SystemProcedure::AsyncAndArray), "$async$and$array")],
    );
    test_lex(
        "$sdf_annotate",
        [(Sp(SystemProcedure::SdfAnnotate), "$sdf_annotate")],
    );
    test_lex("$displaya", [(NonstandardSystemProcedure, "$displaya")]);
    test_lex("$", [(EmptySystemProcedure, "$")]);
    test_lex(
        "$unknown_proc",
        [(NonstandardSystemProcedure, "$unknown_proc")],
    );
}

#[test]
fn lex_system_procedure_keyword_collision() {
    test_lex(
        "signed $signed unsigned $unsigned realtime $realtime time $time",
        [
            (Kw(Keyword::Signed), "signed"),
            (Space, " "),
            (Sp(SystemProcedure::Signed), "$signed"),
            (Space, " "),
            (Kw(Keyword::Unsigned), "unsigned"),
            (Space, " "),
            (Sp(SystemProcedure::Unsigned), "$unsigned"),
            (Space, " "),
            (Kw(Keyword::Realtime), "realtime"),
            (Space, " "),
            (Sp(SystemProcedure::Realtime), "$realtime"),
            (Space, " "),
            (Kw(Keyword::Time), "time"),
            (Space, " "),
            (Sp(SystemProcedure::Time), "$time"),
        ],
    );
}

#[test]
fn system_procedures_table_is_in_sync() {
    let procedures: Vec<&str> = include_str!("tests/system_procedure.txt")
        .lines()
        .filter(|l| !l.is_empty())
        .collect();
    assert_eq!(procedures.len(), 122);
    for name in procedures {
        assert!(
            match_system_procedure(name).is_some(),
            "system procedure `{name}` missing from match_system_procedure"
        );
    }
}

#[test]
fn lex_compiler_directives() {
    test_lex("`define", [(Cd(CompilerDirective::Define), "`define")]);
    test_lex("`include", [(Cd(CompilerDirective::Include), "`include")]);
    test_lex(
        "`timescale",
        [(Cd(CompilerDirective::Timescale), "`timescale")],
    );
    test_lex("`MY_MACRO", [(SimpleMacro, "`MY_MACRO")]);
    test_lex("`define_macro", [(SimpleMacro, "`define_macro")]);
    test_lex(
        "`\\+++fff***  ",
        [(EscapedMacro, "`\\+++fff***"), (Space, "  ")],
    );
    test_lex("`\\u1234fff***", [(EscapedMacro, "`\\u1234fff***")]);
    test_lex("` `", [(EmptyMacro, "`"), (Space, " "), (EmptyMacro, "`")]);
    test_lex(
        "`\\ `\\",
        [
            (EmptyEscapedMacro, "`\\"),
            (Space, " "),
            (EmptyEscapedMacro, "`\\"),
        ],
    );
}

#[test]
fn lex_compiler_directive_keyword_collision() {
    test_lex(
        "else `else\nifdef `ifdef endcelldefine `endcelldefine",
        [
            (Kw(Keyword::Else), "else"),
            (Space, " "),
            (Cd(CompilerDirective::Else), "`else"),
            (Newline, "\n"),
            (SimpleIdentifier, "ifdef"),
            (Space, " "),
            (Cd(CompilerDirective::Ifdef), "`ifdef"),
            (Space, " "),
            (SimpleIdentifier, "endcelldefine"),
            (Space, " "),
            (Cd(CompilerDirective::Endcelldefine), "`endcelldefine"),
        ],
    );
}

#[test]
fn compiler_directives_table_is_in_sync() {
    let directives: Vec<&str> = include_str!("tests/compiler_directives.txt")
        .lines()
        .filter(|l| !l.is_empty())
        .collect();
    assert_eq!(directives.len(), 19);
    for name in directives {
        assert!(
            match_compiler_directive(name).is_some(),
            "compiler directive `{name}` missing from match_compiler_directive"
        );
    }
}
