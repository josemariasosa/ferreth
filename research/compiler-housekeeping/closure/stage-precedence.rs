
#[test]
fn scratch_projection_mismatch_preserves_binding_error() {
    let mut fragment = stop_fragment();
    fragment.source = fragment.source.replace(
        "    jal zero, normal_exit\n",
        "    li t0, 0x12345\n    jal zero, normal_exit\n",
    );
    let fragments = [fragment];
    let source = emit(&fragments, &publisher_inventory(&fragments));
    let projected = source.lines().map(str::trim)
        .filter(|line| !line.is_empty() && !line.ends_with(':')).count() * 4;
    let image = assemble_image(&source).expect("expanded source assembles");
    assert_ne!(image.len(), projected);
    let error = compose(&fragments).unwrap_err();
    println!("projected={projected} actual={} error={error:?}", image.len());
    assert!(matches!(&error, CompileError::Link { description }
        if description.starts_with("RV64 final-image verification failed:")
            && !description.contains("assembled image length differs")));
}
