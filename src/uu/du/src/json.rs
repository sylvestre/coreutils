// This file is part of the uutils coreutils package.
//
// For the full copyright and license information, please view the LICENSE
// file that was distributed with this source code.

//! `--output-format=json`: one record per line the text output prints, keyed
//! like jc's `du` parser.

use std::path::Path;

use uucore::json::{Map, Value};

/// `size` is always in bytes (or inodes with `--inodes`), even when the text
/// output would use another unit (`-h`, `-k`, `-B`...).
pub(crate) fn record(size: u64, path: &Path) -> Value {
    let mut record = Map::new();
    record.insert("size", size);
    record.insert_os("name", path.as_os_str());
    Value::Object(record)
}
