// Copyright (c) Aptos Foundation
// Licensed pursuant to the Innovation-Enabling Source Code License, available at https://github.com/aptos-labs/aptos-core/blob/main/LICENSE

use crate::{
    state_store::state_value::StateValueMetadata,
    write_set::WriteOp,
};
use bytes::Bytes;

#[test]
fn test_write_op_debug_format() {
    let bytes = Bytes::from(vec![0x01, 0x02, 0x03, 0xff]);
    let metadata = StateValueMetadata::none();

    // Creation
    let op = WriteOp::creation(bytes.clone(), metadata.clone());
    let output = format!("{:?}", op);

    let expected_creation = "Creation(010203ff, metadata:StateValueMetadata { inner: None })";
    assert_eq!(output, expected_creation);

    // Modification
    let op = WriteOp::modification(bytes.clone(), metadata);
    let output = format!("{:?}", op);

    let expected_modification = "Modification(010203ff, metadata:StateValueMetadata { inner: None })";
    assert_eq!(output, expected_modification);
}
