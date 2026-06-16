#![allow(warnings)]
//#![recursion_limit = "1024"]
mod flattened_tree;
#[cfg(test)]
mod tests;

pub mod bindings;
pub mod comment;
pub mod error;
pub mod expr;
pub mod lexer;
pub mod noder;
pub mod path;
pub mod ref_tag;
pub mod token;

use token::*;
use error::*;
use expr::*;
use noder::*;

use lexer::Lexer;


fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("src/tests");
    let dir = std::fs::read_dir(path).unwrap();

    let mut content = String::with_capacity(1024);

    let now = std::time::Instant::now();

    let b = bumpalo::Bump::new();
    //let a = b.alloc(0);

    let mut v = bumpalo::collections::Vec::new_in(&b);

    let a = v.push("");
    



    let mut num_err = 0;
    let mut num_entry = 0;

    /*
    for entry in dir {
        content.clear();
        let e = entry.unwrap();

        let metadata = e.metadata().unwrap();
        if metadata.is_dir() || metadata.is_symlink() {
            continue;
        }

        let path = e.path();

        let mut file = std::fs::File::open(&path).unwrap();

        let file_name = path.file_name().unwrap().to_str().unwrap();
        let file_ext = path.extension().unwrap().to_str().unwrap();

        if file_ext == "rs" {
            continue;
        }

        use std::io::Read;
        file.read_to_string(&mut content).unwrap();

        let mut lex = Lexer::from_str(&content).lenient();

        //let filter_path = Some("bad_graph_root1.dts");
        let filter_path: Option<&str> = None;
        //let filter_path = Some(Path::new(""));

        match filter_path {
            Some(p) if p == file_name => (),
            None => (),
            _ => continue,
        }

        num_entry += 1;

        if let Err((e, toks)) = get_tokens_if_err(&mut lex, &file, false) {
            let s = lex.ctx;

            num_err += 1;
            println!("err in `{path:?}`\n err: {e:?}");

            println!("parser state: {s:?}");

            let rest = &lex.contents[lex.index..];

            println!("rest: \n {rest}\n");

            println!("tokens: \n");
            for tok in toks {
                println!("{tok:?}");
            }
        }
    }
    */

    let mut path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("src/tests");
    path.push("bcm2709_rpi_2_b.dtb");

    let mut contents = Vec::new();
    let mut file = std::fs::File::open(&path).unwrap();


    use std::io::Read;
    file.read_to_end(&mut contents)?;

    let bump_2 = bumpalo::Bump::new();

    let flex = flattened_tree::FlattenedLex::from_bytes(&contents);
    let mut fparser = flattened_tree::FlattenedParser::from_lex(flex, &bump_2);

    let node = fparser.parse_lex().unwrap();

    println!("parsed node: {node:?}");



    /*
    while let Some(tok) = flex.next_token().unwrap() {
        println!("{tok:?}");
        if let flattened_tree::Token::Property(p) = tok {
            let n = p.name(&flex).unwrap();
            println!("{n}");
        }
    }
    */

    let passed = num_entry - num_err;
    println!("\n{num_err} errs, {passed} passed out of {num_entry}");

    //let mut lex = Lexer::from_str("/dts-v1/\n /**/  /* hey */\n/*l h a \n   * a hi!\n*///hello!\n/*aaa   */\n#/*before include*//*2nd*/ include /* after include*/ <b/a.h> /*after path*/     \n #include \"alskdj.h\"\n  /include/ /*inc comment*/ \"b.h\"   \n/memreserve/ 0x01 0x02; /memreserve/ /*comment 1*/ 0x00 /*comment 2*//* comment 2.5*/0x10/*comment 3*/; /memreserve/ /*comment between memreserve and incbin*//incbin/(\"ew\") /*between incbin and semi*/;  /memreserve/ /*comment between memreserve and include*//include/\"ew 2\" /*between include and semi*/;   / /* cmt */        /* cmt 2*//*comment inside root*/{\n/delete-property/ node-name; /delete-property/ /*before prop*/node-name-2 /*after prop*/; /delete-node/ /* before comment name*/ node-name-3/*after comment name*/; //nested cc comment   \n  /*nested c comment*/ /* nested \n multiline \n comment */ /delete-node/ /*before ref*/&/*in ref*/node-ref/*after ref*/ ; /omit-if-no-ref/ node_label  : subnode-name@123 {}; node_label-2: subnode-name-2@124 {}; prop; prop_label:/* breaks? */prop_label2: /* comment here */ prop-2/* prop after comment     */; inc-prop1 = /incbin/ (\"path\"); inc-prop2 = /incbin/ (/*insde*/\"path\", 0x01); inc-prop3 = /incbin/(\"p\",0x02,0x03);  inc-prop4 = incbin-label: /incbin//*    salksjdalskdj   */(/*in here*/\"p\"/*asd*/,/*aaa*/0x10/*alksdj*/,/*laksjd*/0x20/*adlk*/); /incbin/ /* c1*/(/*c2*/\"standalone/path\"/*c3*/)/*c4*/;  /incbin/ /* c1*/(/*c2*/\"standalone/path/no-semi\"/*c3*/)/*c4*/   label: /incbin/(\"standalone/path2\", 0x02, 0x03)  /*comment*/         = <(/incbin//*comment in incbin in prop value*/(\"incbin/in/prop/values\") + /incbin/(\"\"))>, [bracket-incbin-label: /incbin/(\"val/in/brackets\"/*comment in incbin in bracket*/) 0203]; \n     inc-prop1 = /include/ \"path\";  inc-prop4 = include-label: /include//*    salksjdalskdj   */\"p\"; /include/ /* c1*//*c2*/\"standalone/path\"/*c3*//*c4*/;  label: /include/\"standalone/path2\" /*comment*/         = <(/include//*comment in include in prop value*/\"include/in/prop/values\" - /include/\"\")>, [bracket-include-label: /include//*comment in include in bracket*/\"val/in/brackets\" 0203];   prop-incbin-early /incbin/(\"\");    \nprop-3 /* before eq */ = /* here? */ \"0\" /* also here*/ ; prop-4 = /* maybe here */[0102  byte-label: /* hm? */   93  ]; prop-5 = \"value 1\", label: label2: [1234 /*byte comment *//**/] end:; p2 = <0 0 0 0\n 1 1 1 1 '\n'  >; prop-6 = < label1: & a label2:&b label-3:   &c >; prop-7 = <path-label /*path label comment*/: &{path} &/*del*/{/path/two}>; prop-8 = label:   &  /* alskdjlkasdj */  label-name ; prop-10 = </* h */ /**//**/  1 /* ? */ label: /**/ ((/*comment #1*/ 2 /* comment here */ >> 1) ? 3 : 4) >;  bits-property = /bits//*before size*/32/**/ <0 0 1>;  \n};\n & /**/ a2  {};    &/* here */ /**/ abc /* after ref*/{ subnode /* after */ {}; }; & /* comment before path*/        {/path/to} /* after path */      {};").with_comments();

    //let mut lex = Lexer::from_str("/dts-v1/;\n # /**/ include /**/ <b/a.h> /*after path*/     \n #include \"alskdj.h\"\n  /include/ /*inc comment*/ \"b.h\"   \n/memreserve/ 0x01 0x02; /memreserve/ /*comment 1*/ 0x00 /*comment 2*//* comment 2.5*/0x10/*comment 3*/; /memreserve/ /*comment between memreserve and incbin*//incbin/(\"ew\") /*between incbin and semi*/;  /memreserve/ /*comment between memreserve and include*//include/\"ew 2\" /*between include and semi*/;   / /* cmt */        /* cmt 2*//*comment inside root*/{\n/delete-property/ node-name; /delete-property/ /*before prop*/node-name-2 /*after prop*/; /delete-node/ /* before comment name*/ node-name-3/*after comment name*/; //nested cc comment   \n  /*nested c comment*/ /* nested \n multiline \n comment */ /delete-node/ /*before ref*/&/*in ref*/node-ref/*after ref*/ ; /omit-if-no-ref/ node_label  : subnode-name@123 {}; node_label-2: subnode-name-2@124 {}; prop; prop_label:/* breaks? */prop_label2: /* comment here */ prop-2/* prop after comment     */; inc-prop1 = /incbin/ (\"path\"); inc-prop2 = /incbin/ (/*insde*/\"path\", 0x01); inc-prop3 = /incbin/(\"p\",0x02,0x03);  inc-prop4 = incbin-label: /incbin//*    salksjdalskdj   */(/*in here*/\"p\"/*asd*/,/*aaa*/0x10/*alksdj*/,/*laksjd*/0x20/*adlk*/); /incbin/ /* c1*/(/*c2*/\"standalone/path\"/*c3*/)/*c4*/;  /incbin/ /* c1*/(/*c2*/\"standalone/path/no-semi\"/*c3*/)/*c4*/   label: /incbin/(\"standalone/path2\", 0x02, 0x03)  /*comment*/         = <(/incbin//*comment in incbin in prop value*/(\"incbin/in/prop/values\") + /incbin/(\"\"))>, [bracket-incbin-label: /incbin/(\"val/in/brackets\"/*comment in incbin in bracket*/) 0203]; \n     inc-prop1 = /include/ \"path\";  inc-prop4 = include-label: /include//*    salksjdalskdj   */\"p\"; /include/ /* c1*//*c2*/\"standalone/path\"/*c3*//*c4*/;  label: /include/\"standalone/path2\" /*comment*/         = <(/include//*comment in include in prop value*/\"include/in/prop/values\" - /include/\"\")>, [bracket-include-label: /include//*comment in include in bracket*/\"val/in/brackets\" 0203];   prop-incbin-early /incbin/(\"\");    \nprop-3 /* before eq */ = /* here? */ \"0\" /* also here*/ ; prop-4 = /* maybe here */[0102  byte-label: /* hm? */   93  ]; prop-5 = \"value 1\", label: label2: [1234 /*byte comment *//**/] end:; p2 = <0 0 0 0\n 1 1 1 1 '\n'  >; prop-6 = < label1: & a label2:&b label-3:   &c >; prop-7 = <path-label /*path label comment*/: &{path} &/*del*/{/path/two}>; prop-8 = label:   &  /* alskdjlkasdj */  label-name ; prop-10 = </* h */ /**//**/  1 /* ? */ label: /**/ ((/*comment #1*/ 2 /* comment here */ >> 1) ? 3 : 4) >;  bits-property = /bits//*before size*/32/**/ <0 0 1>;  \n};\n & /**/ a2  {};    &/* here */ /**/ abc /* after ref*/{ subnode /* after */ {}; }; & /* comment before path*/        {/path/to} /* after path */      {};");

    //TODO: support for having no comments show on the lexer.

    //let mut lex = Lexer::from_str("/ {}; /omit-if-no-ref/&{node_label/subnode1}; /omit-if-no-ref/&node2_label;");
    //

    //let mut lex = Lexer::from_str(" / /**/   {};");

    //let mut lex = Lexer::from_str("#      0 \"file\"");
    //let mut lex = Lexer::from_str("# /*1*/ line/*2*//*3*/123/*4*//*5*/\"path\" /*6*/ /*7*/ \n");
    //let mut lex = Lexer::from_str("/ { \n#100 \"\\\"a.dts\" 2\n#200 \"\\\\b.dts\"\n # line 40 \"abc123\\\".dts\"\n};").with_comments();

    //let mut lex = Lexer::from_str("");

    let bump = bumpalo::Bump::new();
    let lex = Lexer::from_str("/{ labela: subnode { labelb: labelc: subsubnode@1 {};  labelp: prop1; labelp2: prop2 = labelpvo: [00 labelpvi: 01ff]; stringprop = b4l: \"\" al: ; }; subnode2 {}; };");
    let mut parser = Noder::from_lex(lex, &bump);

    let node = parser.parse_lex().unwrap();

    println!("{node:?}");

    let refr_node = parser.refr_label(&Label::new("labela"));
    let refr_node_2 = parser.refr_label(&Label::new("labelb"));
    let refr_prop = parser.refr_label(&Label::new("labelp"));
    let refr_prop_val_inner = parser.refr_label(&Label::new("labelpvo"));
    let refr_prop_val_outer = parser.refr_label(&Label::new("labelpvi"));

    //let subnode = node.find_node("/subnode/subsubnode@1");


    //((1 + 2) + ((3 + 4) + 4))

    //println!("\nsubnode: {subnode:?}\n");

    println!("referenced node: {refr_node:?}");
    println!("referenced node 2: {refr_node_2:?}");
    println!("referenced prop: {refr_prop:?}");
    println!("referenced prop val inner: {refr_prop_val_inner:?}");
    println!("referenced prop val outer: {refr_prop_val_outer:?}");

    let mut lex = Lexer::from_str("/ { vals = <(1 + 2) (1 + 2)>; }");


    while let Some(token) = lex.next_token()? {
        println!("tok: {token:?}");
    }

    let dur = now.elapsed();

    crate::bindings::tests::all_test();

    println!("\nlexing done in {dur:?}");
    Ok(())
}
