use std;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Newline,
    EscapedNewline,
    Space,
    OnelineComment,
    BlockComment,
    String,
    SimpleIdentifier,
    EscapedIdentifier,
    Macro,

    // Warnings for Lexer
    NonstandardSystemProcedure,

    // Errors for Lexer
    Unknown,
    EmptyEscape,
    UnfinishedEscape,
    UnfinishedBlockComment,
    UnfinishedString,
    EmptySystemProcedure,
    EmptyCompilerDirective,

    // Keywords
    KwAlways,
    KwAnd,
    KwAssign,
    KwAutomatic,
    KwBegin,
    KwBuf,
    KwBufif0,
    KwBufif1,
    KwCase,
    KwCasex,
    KwCasez,
    KwCell,
    KwCmos,
    KwConfig,
    KwDeassign,
    KwDefault,
    KwDefparam,
    KwDesign,
    KwDisable,
    KwEdge,
    KwElse,
    KwEnd,
    KwEndcase,
    KwEndconfig,
    KwEndfunction,
    KwEndgenerate,
    KwEndmodule,
    KwEndprimitive,
    KwEndspecify,
    KwEndtable,
    KwEndtask,
    KwEvent,
    KwFor,
    KwForce,
    KwForever,
    KwFork,
    KwFunction,
    KwGenerate,
    KwGenvar,
    KwHighz0,
    KwHighz1,
    KwIf,
    KwIfnone,
    KwIncdir,
    KwInclude,
    KwInitial,
    KwInout,
    KwInput,
    KwInstance,
    KwInteger,
    KwJoin,
    KwLarge,
    KwLiblist,
    KwLibrary,
    KwLocalparam,
    KwMacromodule,
    KwMedium,
    KwModule,
    KwNand,
    KwNegedge,
    KwNmos,
    KwNor,
    KwNoshowcancelled,
    KwNot,
    KwNotif0,
    KwNotif1,
    KwOr,
    KwOutput,
    KwParameter,
    KwPmos,
    KwPosedge,
    KwPrimitive,
    KwPull0,
    KwPull1,
    KwPulldown,
    KwPullup,
    KwPulsestyleOnevent,
    KwPulsestyleOndetect,
    KwRcmos,
    KwReal,
    KwRealtime,
    KwReg,
    KwRelease,
    KwRepeat,
    KwRnmos,
    KwRpmos,
    KwRtran,
    KwRtranif0,
    KwRtranif1,
    KwScalared,
    KwShowcancelled,
    KwSigned,
    KwSmall,
    KwSpecify,
    KwSpecparam,
    KwStrong0,
    KwStrong1,
    KwSupply0,
    KwSupply1,
    KwTable,
    KwTask,
    KwTime,
    KwTran,
    KwTranif0,
    KwTranif1,
    KwTri,
    KwTri0,
    KwTri1,
    KwTriand,
    KwTrior,
    KwTrireg,
    KwUnsigned,
    KwUse,
    KwUwire,
    KwVectored,
    KwWait,
    KwWand,
    KwWeak0,
    KwWeak1,
    KwWhile,
    KwWire,
    KwWor,
    KwXnor,
    KwXor,

    // Compiler Directives
    CdBeginKeywords,
    CdCelldefine,
    CdDefaultNettype,
    CdDefine,
    CdElse,
    CdElsif,
    CdEndKeywords,
    CdEndcelldefine,
    CdEndif,
    CdIfdef,
    CdIfndef,
    CdInclude,
    CdLine,
    CdNounconnectedDrive,
    CdPragma,
    CdResetall,
    CdTimescale,
    CdUnconnectedDrive,
    CdUndef,

    // System Procedures (System tasks and functions)
    SpDisplay,
    SpDisplayb,
    SpDisplayh,
    SpDisplayo,
    SpStrobe,
    SpStrobeb,
    SpStrobeh,
    SpStrobeo,
    SpWrite,
    SpWriteb,
    SpWriteh,
    SpWriteo,
    SpMonitor,
    SpMonitorb,
    SpMonitorh,
    SpMonitoro,
    SpMonitoroff,
    SpMonitoron,
    SpFclose,
    SpFdisplay,
    SpFdisplayb,
    SpFdisplayh,
    SpFdisplayo,
    SpFstrobe,
    SpFstrobeb,
    SpFstrobeh,
    SpFstrobeo,
    SpSwrite,
    SpSwriteb,
    SpSwriteh,
    SpSwriteo,
    SpFscanf,
    SpFread,
    SpFseek,
    SpFflush,
    SpFeof,
    SpSdfAnnotate,
    SpFopen,
    SpFwrite,
    SpFwriteb,
    SpFwriteh,
    SpFwriteo,
    SpFmonitor,
    SpFmonitorb,
    SpFmonitorh,
    SpFmonitoro,
    SpSformat,
    SpFgetc,
    SpUngetc,
    SpFgets,
    SpSscanf,
    SpRewind,
    SpFtell,
    SpFerror,
    SpReadmemb,
    SpReadmemh,
    SpPrinttimescale,
    SpTimeformat,
    SpFinish,
    SpStop,
    SpAsyncAndArray,
    SpAsyncNandArray,
    SpAsyncOrArray,
    SpAsyncAndPlane,
    SpAsyncNandPlane,
    SpAsyncOrPlane,
    SpAsyncNorArray,
    SpSyncAndArray,
    SpSyncNandArray,
    SpSyncOrArray,
    SpSyncNorArray,
    SpAsyncNorPlane,
    SpSyncAndPlane,
    SpSyncNandPlane,
    SpSyncOrPlane,
    SpSyncNorPlane,
    SpQInitialize,
    SpQRemove,
    SpQExam,
    SpQAdd,
    SpQFull,
    SpRealtime,
    SpTime,
    SpStime,
    SpBitstoreal,
    SpItor,
    SpSigned,
    SpRealtobits,
    SpRtoi,
    SpUnsigned,
    SpRandom,
    SpDistErlang,
    SpDistNormal,
    SpDistT,
    SpDistChiSquare,
    SpDistExponential,
    SpDistPoisson,
    SpDistUniform,
    SpTestPlusargs,
    SpValuePlusargs,
    SpClog2,
    SpLn,
    SpLog10,
    SpExp,
    SpSqrt,
    SpPow,
    SpFloor,
    SpCeil,
    SpSin,
    SpCos,
    SpTan,
    SpAsin,
    SpAcos,
    SpAtan,
    SpAtan2,
    SpHypot,
    SpSinh,
    SpCosh,
    SpTanh,
    SpAsinh,
    SpAcosh,
    SpAtanh,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: std::ops::Range<usize>,
}

pub struct Lexer<'a> {
    text: &'a str,
    pos: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { text: text, pos: 0 }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        let start = self.pos;
        let mut chars = self.text[self.pos..].chars();

        let c = chars.next()?;
        let kind = if c == '\n' {
            self.pos += '\n'.len_utf8();
            TokenKind::Newline
        } else if c == '\\' {
            self.pos += c.len_utf8();
            match chars.next() {
                Some(c) if c == '\n' => {
                    self.pos += c.len_utf8();
                    TokenKind::EscapedNewline
                }
                Some(c) if c.is_whitespace() => TokenKind::EmptyEscape,
                Some(c) => {
                    self.pos += c.len_utf8();
                    loop {
                        match chars.next() {
                            Some(c) if !c.is_whitespace() => {
                                self.pos += c.len_utf8();
                            }
                            _ => {
                                break TokenKind::EscapedIdentifier;
                            }
                        }
                    }
                }
                None => TokenKind::UnfinishedEscape,
            }
        } else if c.is_whitespace() && c != '\n' {
            self.pos += c.len_utf8();
            loop {
                match chars.next() {
                    Some(c) if c.is_whitespace() && c != '\n' => {
                        self.pos += c.len_utf8();
                    }
                    _ => {
                        break;
                    }
                }
            }
            TokenKind::Space
        } else if c == '/' {
            self.pos += c.len_utf8();
            match chars.next() {
                Some(c) if c == '/' => {
                    self.pos += c.len_utf8();
                    let mut nc1 = chars.next();
                    let mut nc2 = chars.next();
                    loop {
                        match (nc1, nc2) {
                            (Some(c1), _) if c1 == '\n' => {
                                break;
                            }
                            (Some(c1), Some(c2)) if c1 == '\\' && c2 == '\n' => {
                                break;
                            }
                            (Some(c1), _) => {
                                self.pos += c1.len_utf8();
                                nc1 = nc2;
                                nc2 = chars.next();
                            }
                            (None, _) => {
                                break;
                            }
                        }
                    }
                    TokenKind::OnelineComment
                }
                Some(c) if c == '*' => {
                    self.pos += c.len_utf8();
                    let mut nc1 = chars.next();
                    let mut nc2 = chars.next();
                    loop {
                        match (nc1, nc2) {
                            (Some(c1), Some(c2)) if c1 == '*' && c2 == '/' => {
                                self.pos += c1.len_utf8() + c2.len_utf8();
                                break TokenKind::BlockComment;
                            }
                            (Some(c1), _) if c1 == '\n' => {
                                self.pos += c1.len_utf8();
                                nc1 = nc2;
                                nc2 = chars.next();
                            }
                            (Some(c1), _) => {
                                self.pos += c1.len_utf8();
                                nc1 = nc2;
                                nc2 = chars.next();
                            }
                            (None, _) => {
                                break TokenKind::UnfinishedBlockComment;
                            }
                        }
                    }
                }
                _ => TokenKind::Unknown,
            }
        } else if c == '"' {
            self.pos += c.len_utf8();
            let mut nc1 = chars.next();
            let mut nc2 = chars.next();
            loop {
                match (nc1, nc2) {
                    (Some(c1), Some(c2)) if c1 == '\\' => {
                        self.pos += c1.len_utf8() + c2.len_utf8();
                        nc1 = chars.next();
                        nc2 = chars.next();
                    }
                    (Some(c1), None) if c1 == '\\' => {
                        self.pos += c1.len_utf8();
                        break TokenKind::UnfinishedString;
                    }
                    (Some(c1), _) if c1 == '"' => {
                        self.pos += c1.len_utf8();
                        break TokenKind::String;
                    }
                    (Some(c1), _) => {
                        self.pos += c1.len_utf8();
                        nc1 = nc2;
                        nc2 = chars.next();
                    }
                    (None, _) => {
                        break TokenKind::UnfinishedString;
                    }
                }
            }
        } else if c.is_alphabetic() || c == '_' {
            self.pos += c.len_utf8();
            loop {
                match chars.next() {
                    Some(c) if c.is_alphanumeric() || c == '_' || c == '$' => {
                        self.pos += c.len_utf8();
                    }
                    _ => {
                        break;
                    }
                }
            }
            match_keyword(&self.text[start..self.pos])
        } else if c == '`' {
            self.pos += c.len_utf8();
            match chars.next() {
                Some(c) if c.is_alphabetic() || c == '_' => {
                    self.pos += c.len_utf8();
                    loop {
                        match chars.next() {
                            Some(c) if c.is_alphanumeric() || c == '_' => {
                                self.pos += c.len_utf8();
                            }
                            _ => {
                                break match_compiler_directive(&self.text[start + 1..self.pos]);
                            }
                        }
                    }
                }
                _ => TokenKind::EmptyCompilerDirective,
            }
        } else if c == '$' {
            self.pos += c.len_utf8();
            match chars.next() {
                Some(c) if c.is_alphanumeric() || c == '_' || c == '$' => {
                    self.pos += c.len_utf8();
                    loop {
                        match chars.next() {
                            Some(c) if c.is_alphanumeric() || c == '_' || c == '$' => {
                                self.pos += c.len_utf8();
                            }
                            _ => {
                                break;
                            }
                        }
                    }
                    match_system_procedure(&self.text[start..self.pos])
                }
                _ => TokenKind::EmptySystemProcedure,
            }
        } else {
            self.pos += c.len_utf8();
            TokenKind::Unknown
        };

        let span = start..self.pos;
        Some(Token { kind, span })
    }
}

fn match_keyword(s: &str) -> TokenKind {
    match s {
        "always" => TokenKind::KwAlways,
        "and" => TokenKind::KwAnd,
        "assign" => TokenKind::KwAssign,
        "automatic" => TokenKind::KwAutomatic,
        "begin" => TokenKind::KwBegin,
        "buf" => TokenKind::KwBuf,
        "bufif0" => TokenKind::KwBufif0,
        "bufif1" => TokenKind::KwBufif1,
        "case" => TokenKind::KwCase,
        "casex" => TokenKind::KwCasex,
        "casez" => TokenKind::KwCasez,
        "cell" => TokenKind::KwCell,
        "cmos" => TokenKind::KwCmos,
        "config" => TokenKind::KwConfig,
        "deassign" => TokenKind::KwDeassign,
        "default" => TokenKind::KwDefault,
        "defparam" => TokenKind::KwDefparam,
        "design" => TokenKind::KwDesign,
        "disable" => TokenKind::KwDisable,
        "edge" => TokenKind::KwEdge,
        "else" => TokenKind::KwElse,
        "end" => TokenKind::KwEnd,
        "endcase" => TokenKind::KwEndcase,
        "endconfig" => TokenKind::KwEndconfig,
        "endfunction" => TokenKind::KwEndfunction,
        "endgenerate" => TokenKind::KwEndgenerate,
        "endmodule" => TokenKind::KwEndmodule,
        "endprimitive" => TokenKind::KwEndprimitive,
        "endspecify" => TokenKind::KwEndspecify,
        "endtable" => TokenKind::KwEndtable,
        "endtask" => TokenKind::KwEndtask,
        "event" => TokenKind::KwEvent,
        "for" => TokenKind::KwFor,
        "force" => TokenKind::KwForce,
        "forever" => TokenKind::KwForever,
        "fork" => TokenKind::KwFork,
        "function" => TokenKind::KwFunction,
        "generate" => TokenKind::KwGenerate,
        "genvar" => TokenKind::KwGenvar,
        "highz0" => TokenKind::KwHighz0,
        "highz1" => TokenKind::KwHighz1,
        "if" => TokenKind::KwIf,
        "ifnone" => TokenKind::KwIfnone,
        "incdir" => TokenKind::KwIncdir,
        "include" => TokenKind::KwInclude,
        "initial" => TokenKind::KwInitial,
        "inout" => TokenKind::KwInout,
        "input" => TokenKind::KwInput,
        "instance" => TokenKind::KwInstance,
        "integer" => TokenKind::KwInteger,
        "join" => TokenKind::KwJoin,
        "large" => TokenKind::KwLarge,
        "liblist" => TokenKind::KwLiblist,
        "library" => TokenKind::KwLibrary,
        "localparam" => TokenKind::KwLocalparam,
        "macromodule" => TokenKind::KwMacromodule,
        "medium" => TokenKind::KwMedium,
        "module" => TokenKind::KwModule,
        "nand" => TokenKind::KwNand,
        "negedge" => TokenKind::KwNegedge,
        "nmos" => TokenKind::KwNmos,
        "nor" => TokenKind::KwNor,
        "noshowcancelled" => TokenKind::KwNoshowcancelled,
        "not" => TokenKind::KwNot,
        "notif0" => TokenKind::KwNotif0,
        "notif1" => TokenKind::KwNotif1,
        "or" => TokenKind::KwOr,
        "output" => TokenKind::KwOutput,
        "parameter" => TokenKind::KwParameter,
        "pmos" => TokenKind::KwPmos,
        "posedge" => TokenKind::KwPosedge,
        "primitive" => TokenKind::KwPrimitive,
        "pull0" => TokenKind::KwPull0,
        "pull1" => TokenKind::KwPull1,
        "pulldown" => TokenKind::KwPulldown,
        "pullup" => TokenKind::KwPullup,
        "pulsestyle_onevent" => TokenKind::KwPulsestyleOnevent,
        "pulsestyle_ondetect" => TokenKind::KwPulsestyleOndetect,
        "rcmos" => TokenKind::KwRcmos,
        "real" => TokenKind::KwReal,
        "realtime" => TokenKind::KwRealtime,
        "reg" => TokenKind::KwReg,
        "release" => TokenKind::KwRelease,
        "repeat" => TokenKind::KwRepeat,
        "rnmos" => TokenKind::KwRnmos,
        "rpmos" => TokenKind::KwRpmos,
        "rtran" => TokenKind::KwRtran,
        "rtranif0" => TokenKind::KwRtranif0,
        "rtranif1" => TokenKind::KwRtranif1,
        "scalared" => TokenKind::KwScalared,
        "showcancelled" => TokenKind::KwShowcancelled,
        "signed" => TokenKind::KwSigned,
        "small" => TokenKind::KwSmall,
        "specify" => TokenKind::KwSpecify,
        "specparam" => TokenKind::KwSpecparam,
        "strong0" => TokenKind::KwStrong0,
        "strong1" => TokenKind::KwStrong1,
        "supply0" => TokenKind::KwSupply0,
        "supply1" => TokenKind::KwSupply1,
        "table" => TokenKind::KwTable,
        "task" => TokenKind::KwTask,
        "time" => TokenKind::KwTime,
        "tran" => TokenKind::KwTran,
        "tranif0" => TokenKind::KwTranif0,
        "tranif1" => TokenKind::KwTranif1,
        "tri" => TokenKind::KwTri,
        "tri0" => TokenKind::KwTri0,
        "tri1" => TokenKind::KwTri1,
        "triand" => TokenKind::KwTriand,
        "trior" => TokenKind::KwTrior,
        "trireg" => TokenKind::KwTrireg,
        "unsigned" => TokenKind::KwUnsigned,
        "use" => TokenKind::KwUse,
        "uwire" => TokenKind::KwUwire,
        "vectored" => TokenKind::KwVectored,
        "wait" => TokenKind::KwWait,
        "wand" => TokenKind::KwWand,
        "weak0" => TokenKind::KwWeak0,
        "weak1" => TokenKind::KwWeak1,
        "while" => TokenKind::KwWhile,
        "wire" => TokenKind::KwWire,
        "wor" => TokenKind::KwWor,
        "xnor" => TokenKind::KwXnor,
        "xor" => TokenKind::KwXor,
        _ => TokenKind::SimpleIdentifier,
    }
}

fn match_system_procedure(s: &str) -> TokenKind {
    match s {
        "$display" => TokenKind::SpDisplay,
        "$displayb" => TokenKind::SpDisplayb,
        "$displayh" => TokenKind::SpDisplayh,
        "$displayo" => TokenKind::SpDisplayo,
        "$strobe" => TokenKind::SpStrobe,
        "$strobeb" => TokenKind::SpStrobeb,
        "$strobeh" => TokenKind::SpStrobeh,
        "$strobeo" => TokenKind::SpStrobeo,
        "$write" => TokenKind::SpWrite,
        "$writeb" => TokenKind::SpWriteb,
        "$writeh" => TokenKind::SpWriteh,
        "$writeo" => TokenKind::SpWriteo,
        "$monitor" => TokenKind::SpMonitor,
        "$monitorb" => TokenKind::SpMonitorb,
        "$monitorh" => TokenKind::SpMonitorh,
        "$monitoro" => TokenKind::SpMonitoro,
        "$monitoroff" => TokenKind::SpMonitoroff,
        "$monitoron" => TokenKind::SpMonitoron,
        "$fclose" => TokenKind::SpFclose,
        "$fdisplay" => TokenKind::SpFdisplay,
        "$fdisplayb" => TokenKind::SpFdisplayb,
        "$fdisplayh" => TokenKind::SpFdisplayh,
        "$fdisplayo" => TokenKind::SpFdisplayo,
        "$fstrobe" => TokenKind::SpFstrobe,
        "$fstrobeb" => TokenKind::SpFstrobeb,
        "$fstrobeh" => TokenKind::SpFstrobeh,
        "$fstrobeo" => TokenKind::SpFstrobeo,
        "$swrite" => TokenKind::SpSwrite,
        "$swriteb" => TokenKind::SpSwriteb,
        "$swriteh" => TokenKind::SpSwriteh,
        "$swriteo" => TokenKind::SpSwriteo,
        "$fscanf" => TokenKind::SpFscanf,
        "$fread" => TokenKind::SpFread,
        "$fseek" => TokenKind::SpFseek,
        "$fflush" => TokenKind::SpFflush,
        "$feof" => TokenKind::SpFeof,
        "$sdf_annotate" => TokenKind::SpSdfAnnotate,
        "$fopen" => TokenKind::SpFopen,
        "$fwrite" => TokenKind::SpFwrite,
        "$fwriteb" => TokenKind::SpFwriteb,
        "$fwriteh" => TokenKind::SpFwriteh,
        "$fwriteo" => TokenKind::SpFwriteo,
        "$fmonitor" => TokenKind::SpFmonitor,
        "$fmonitorb" => TokenKind::SpFmonitorb,
        "$fmonitorh" => TokenKind::SpFmonitorh,
        "$fmonitoro" => TokenKind::SpFmonitoro,
        "$sformat" => TokenKind::SpSformat,
        "$fgetc" => TokenKind::SpFgetc,
        "$ungetc" => TokenKind::SpUngetc,
        "$fgets" => TokenKind::SpFgets,
        "$sscanf" => TokenKind::SpSscanf,
        "$rewind" => TokenKind::SpRewind,
        "$ftell" => TokenKind::SpFtell,
        "$ferror" => TokenKind::SpFerror,
        "$readmemb" => TokenKind::SpReadmemb,
        "$readmemh" => TokenKind::SpReadmemh,
        "$printtimescale" => TokenKind::SpPrinttimescale,
        "$timeformat" => TokenKind::SpTimeformat,
        "$finish" => TokenKind::SpFinish,
        "$stop" => TokenKind::SpStop,
        "$async$and$array" => TokenKind::SpAsyncAndArray,
        "$async$nand$array" => TokenKind::SpAsyncNandArray,
        "$async$or$array" => TokenKind::SpAsyncOrArray,
        "$async$and$plane" => TokenKind::SpAsyncAndPlane,
        "$async$nand$plane" => TokenKind::SpAsyncNandPlane,
        "$async$or$plane" => TokenKind::SpAsyncOrPlane,
        "$async$nor$array" => TokenKind::SpAsyncNorArray,
        "$sync$and$array" => TokenKind::SpSyncAndArray,
        "$sync$nand$array" => TokenKind::SpSyncNandArray,
        "$sync$or$array" => TokenKind::SpSyncOrArray,
        "$sync$nor$array" => TokenKind::SpSyncNorArray,
        "$async$nor$plane" => TokenKind::SpAsyncNorPlane,
        "$sync$and$plane" => TokenKind::SpSyncAndPlane,
        "$sync$nand$plane" => TokenKind::SpSyncNandPlane,
        "$sync$or$plane" => TokenKind::SpSyncOrPlane,
        "$sync$nor$plane" => TokenKind::SpSyncNorPlane,
        "$q_initialize" => TokenKind::SpQInitialize,
        "$q_remove" => TokenKind::SpQRemove,
        "$q_exam" => TokenKind::SpQExam,
        "$q_add" => TokenKind::SpQAdd,
        "$q_full" => TokenKind::SpQFull,
        "$realtime" => TokenKind::SpRealtime,
        "$time" => TokenKind::SpTime,
        "$stime" => TokenKind::SpStime,
        "$bitstoreal" => TokenKind::SpBitstoreal,
        "$itor" => TokenKind::SpItor,
        "$signed" => TokenKind::SpSigned,
        "$realtobits" => TokenKind::SpRealtobits,
        "$rtoi" => TokenKind::SpRtoi,
        "$unsigned" => TokenKind::SpUnsigned,
        "$random" => TokenKind::SpRandom,
        "$dist_erlang" => TokenKind::SpDistErlang,
        "$dist_normal" => TokenKind::SpDistNormal,
        "$dist_t" => TokenKind::SpDistT,
        "$dist_chi_square" => TokenKind::SpDistChiSquare,
        "$dist_exponential" => TokenKind::SpDistExponential,
        "$dist_poisson" => TokenKind::SpDistPoisson,
        "$dist_uniform" => TokenKind::SpDistUniform,
        "$test$plusargs" => TokenKind::SpTestPlusargs,
        "$value$plusargs" => TokenKind::SpValuePlusargs,
        "$clog2" => TokenKind::SpClog2,
        "$ln" => TokenKind::SpLn,
        "$log10" => TokenKind::SpLog10,
        "$exp" => TokenKind::SpExp,
        "$sqrt" => TokenKind::SpSqrt,
        "$pow" => TokenKind::SpPow,
        "$floor" => TokenKind::SpFloor,
        "$ceil" => TokenKind::SpCeil,
        "$sin" => TokenKind::SpSin,
        "$cos" => TokenKind::SpCos,
        "$tan" => TokenKind::SpTan,
        "$asin" => TokenKind::SpAsin,
        "$acos" => TokenKind::SpAcos,
        "$atan" => TokenKind::SpAtan,
        "$atan2" => TokenKind::SpAtan2,
        "$hypot" => TokenKind::SpHypot,
        "$sinh" => TokenKind::SpSinh,
        "$cosh" => TokenKind::SpCosh,
        "$tanh" => TokenKind::SpTanh,
        "$asinh" => TokenKind::SpAsinh,
        "$acosh" => TokenKind::SpAcosh,
        "$atanh" => TokenKind::SpAtanh,
        _ => TokenKind::NonstandardSystemProcedure,
    }
}

fn match_compiler_directive(s: &str) -> TokenKind {
    match s {
        "begin_keywords" => TokenKind::CdBeginKeywords,
        "celldefine" => TokenKind::CdCelldefine,
        "default_nettype" => TokenKind::CdDefaultNettype,
        "define" => TokenKind::CdDefine,
        "else" => TokenKind::CdElse,
        "elsif" => TokenKind::CdElsif,
        "end_keywords" => TokenKind::CdEndKeywords,
        "endcelldefine" => TokenKind::CdEndcelldefine,
        "endif" => TokenKind::CdEndif,
        "ifdef" => TokenKind::CdIfdef,
        "ifndef" => TokenKind::CdIfndef,
        "include" => TokenKind::CdInclude,
        "line" => TokenKind::CdLine,
        "nounconnected_drive" => TokenKind::CdNounconnectedDrive,
        "pragma" => TokenKind::CdPragma,
        "resetall" => TokenKind::CdResetall,
        "timescale" => TokenKind::CdTimescale,
        "unconnected_drive" => TokenKind::CdUnconnectedDrive,
        "undef" => TokenKind::CdUndef,
        _ => TokenKind::Macro,
    }
}

#[cfg(test)]
mod tests;
