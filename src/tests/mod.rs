use paste::paste;
use crate::lexer::Lexer;
use crate::token::Token;
use crate::PErr;
use crate::flattened_tree::{FlattenedLex, Token as FToken, RPErr};

macro_rules! test_dts_files {
    ($($file:ident),*$(,)?) => {
        //FIXME: add additional tests for lexing with no comment
        $ (
        paste! {
            #[test]
            fn [<lexer_test_ $file>]() -> Result<(), Box<dyn std::error::Error>> {
                let mut p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
                p.push("src/tests");

                let mut file = String::from(std::stringify!($file));
                file.push_str(".dts");
                p.push(&file);

                let mut contents = String::new();
                let mut file = std::fs::File::open(p)?;

                use std::io::Read;
                file.read_to_string(&mut contents)?;

                let mut lex = Lexer::from_str(&contents).with_comments().lenient();
                let mut token = lex.next_token();

                run_err(&mut lex, &mut token);

                match token {
                    Err(_) => Err("".into()),
                    Ok(_) if lex.lenient => {
                        Ok(())
                    }
                    Ok(_) => Ok(())
                }
            }
        }
        )*
    }
}

fn run_err<'a>(lex: &mut Lexer<'a>, token: &mut Result<Option<Token<'a>>, PErr<'a>>) {
        while let Ok(Some(_)) = token {
            *token = lex.next_token();
        }

        match token {
            Err(_) if !lex.lenient => {
                lex.lenient = true;
                run_err(lex, token);
            }
            _ => (),
        }
}

macro_rules! test_dtb_files {
    ($($file:ident),*$(,)?) => {
        $ (
        paste! {
            #[test]
            fn [<lexer_test_ $file>]() -> Result<(), Box<dyn std::error::Error>> {
                let mut p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
                p.push("src/tests");

                let mut file = String::from(std::stringify!($file));
                file.push_str(".dtb");
                p.push(&file);

                let mut contents = Vec::new();
                let mut file = std::fs::File::open(p)?;

                use std::io::Read;
                file.read_to_end(&mut contents)?;

                let mut lex = FlattenedLex::from_bytes(&contents);
                let mut token = lex.next_token();

                run_bin_err(&mut lex, &mut token);

                match token {
                    Err(_) => Err("".into()),
                    Ok(_) => Ok(())
                }
            }
        }
        )*
    }
}

fn run_bin_err<'a>(lex: &mut FlattenedLex<'a>, token: &mut Result<Option<FToken<'a>>, RPErr<'a>>) {
        while let Ok(Some(_)) = token {
            *token = lex.next_token();
        }
}

test_dts_files! {
    addresses,
    aliases,
    appendprop,
    bad_chosen,
    bad_dma_ranges,
    bad_empty_ranges,
    bad_gpio,
    bad_graph,
    bad_graph_child_address,
    bad_graph_reg_cells,
    bad_graph_root1,
    bad_graph_root2,
    bad_graph_root3,
    bad_graph_root4,
    bad_interrupt_cells,
    bad_interrupt_controller,
    bad_interrupt_map,
    bad_interrupt_map_mask,
    bad_interrupt_map_parent,
    bad_name_property,
    bad_ncells,
    bad_octal_literal,
    bad_phandle_cells,
    bad_reg_ranges,
    bad_size_cells,
    bad_string_props,
    base01,
    boot_cpuid,
    cell_overflow,
    cell_overflow_results,
    char_literal,
    comments,
    comments_cmp,
    default_addr_size,
    delete_reinstate_multilabel,
    delete_reinstate_multilabel_ref,
    dependencies,
    deps_inc1,
    deps_inc2,
    division_by_zero,
    dup_nodename,
    dup_phandle,
    dup_propname,
    embedded_nul,
    embedded_nul_equiv,
    empty,
    escapes,
    extra_terminating_null,
    fdtdump,
    fixup_ref_to_path,
    good_gpio,
    incbin,
    include0,
    include1,
    include2,
    include4,
    include7,
    include8,
    issue_3,
    label01,
    label_repeated,
    line_directives,
    minusone_phandle,
    multilabel,
    multilabel_merge,
    nonexist_label_ref,
    nonexist_node_ref,
    nonexist_node_ref2,
    nul_in_escape,
    nul_in_line_info1,
    nul_in_line_info2,
    obsolete_chosen_interrupt_controller,
    omit_no_ref,
    overlay_bad_fixup_bad_index,
    overlay_bad_fixup_base,
    overlay_bad_fixup_empty,
    overlay_bad_fixup_empty_index,
    overlay_bad_fixup_index_trailing,
    overlay_bad_fixup_path_empty_prop,
    overlay_bad_fixup_path_only,
    overlay_bad_fixup_path_only_sep,
    overlay_bad_fixup_path_prop,
    overlay_base,
    overlay_base_manual_symbols,
    overlay_base_phandle,
    overlay_overlay,
    overlay_overlay_bypath,
    overlay_overlay_local_merge,
    overlay_overlay_long_path,
    overlay_overlay_manual_fixups,
    overlay_overlay_no_fixups,
    overlay_overlay_nosugar,
    overlay_overlay_phandle,
    overlay_overlay_simple,
    path_references,
    pci_bridge_bad1,
    pci_bridge_bad2,
    pci_bridge_ok,
    phandle_args_overflow,
    prop_after_subnode,
    property_iterate,
    propname_escapes,
    references,
    reg_ranges_root,
    reg_without_unit_addr,
    relref_merge,
    reuse_label,
    reuse_label1,
    reuse_label2,
    reuse_label3,
    reuse_label4,
    reuse_label5,
    reuse_label6,
    search_paths,
    search_paths_b,
    sifive,
    sized_cells,
    sourceoutput,
    stacked_overlay_addlabel,
    stacked_overlay_bar,
    stacked_overlay_base,
    stacked_overlay_base_nolabel,
    stacked_overlay_baz,
    stringlist,
    subnode_iterate,
    test,
    test01,
    test_label_ref,
    test_props,
    test_tree1,
    test_tree1_delete,
    test_tree1_label_noderef,
    test_tree1_merge,
    test_tree1_merge_labelled,
    test_tree1_merge_path,
    test_tree1_wrong1,
    test_tree1_wrong2,
    test_tree1_wrong3,
    test_tree1_wrong4,
    test_tree1_wrong5,
    test_tree1_wrong6,
    test_tree1_wrong7,
    test_tree1_wrong8,
    test_tree1_wrong9,
    type_preservation,
    unit_addr_leading_0s,
    unit_addr_leading_0x,
    unit_addr_simple_bus_compatible,
    unit_addr_simple_bus_reg_mismatch,
    unit_addr_unique,
    unit_addr_without_reg,
    value_labels,
    zero_phandle,
}

test_dtb_files! {
    bcm2709_rpi_2_b
}


