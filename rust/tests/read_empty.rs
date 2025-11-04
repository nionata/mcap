#[test]
#[cfg_attr(debug_assertions, should_panic)]
fn bad_reader() {
    let tmpdir = tempfile::tempdir().unwrap();
    let input_path = tmpdir.path().join("input.mcap");

    let file = std::fs::File::create(&input_path).unwrap();
    assert!(input_path.exists());
    let writer = std::io::BufWriter::new(file);
    let mut writer = mcap::WriteOptions::new().create(writer).unwrap();

    let schema_id = writer.add_schema("my-schema", "", &[]).unwrap();
    let _channel_id = writer
        .add_channel(
            schema_id,
            "my-topic",
            "json",
            &std::collections::BTreeMap::new(),
        )
        .unwrap();

    let fd = std::fs::File::open(input_path).unwrap();
    let mapped = unsafe { memmap2::Mmap::map(&fd) }.unwrap();

    let mut reader = mcap::MessageStream::new(&mapped).unwrap();

    // There is an overflow bug in the MCAP reader library. This will panic when compiled in debug mode.
    // https://doc.rust-lang.org/book/ch03-02-data-types.html#integer-overflow
    let result = reader.next();

    // The overflow will saturate at the u64 maximum value when compiled in release mode.
    // https://play.rust-lang.org/?version=stable&mode=release&edition=2024&gist=f6143a79d6ec7aa8eb0badc56569ed09
    // This results in the McapError::UnexpectedEof error being returned.
    let mcap_result = result.unwrap().unwrap_err();
    match mcap_result {
        mcap::McapError::UnexpectedEof => {}
        other => panic!("Unexpected error: {:?}", other),
    }
}
