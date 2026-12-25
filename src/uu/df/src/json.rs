// This file is part of the uutils coreutils package.
//
// For the full copyright and license information, please view the LICENSE
// file that was distributed with this source code.

// spell-checker:ignore Pcent Itotal Iused Iavail Ipcent

//! `--output-format=json`: the rows of the table, keyed like jc's `df` parser.

use uucore::json::{Map, Value};
use uucore::translate;

use crate::Options;
use crate::columns::Column;
use crate::filesystem::Filesystem;
use crate::table::Row;

/// The rows of the table, the `--total` row included. Sizes are exact byte
/// counts and percentages are integers, null where the text shows `-`.
pub(crate) fn to_json(filesystems: Vec<Filesystem>, options: &Options) -> Value {
    let mut records = Vec::new();
    let mut total = Row::new(&translate!("df-total"));
    for filesystem in filesystems {
        if options.show_all_fs || filesystem.usage.blocks > 0 {
            let row = Row::from_filesystem(filesystem);
            records.push(record(&row, options));
            total += row;
        }
    }
    // Like the table, nothing is listed when every path was rejected, and the
    // total is labelled under the target column when there is no source one.
    if options.show_total && !records.is_empty() {
        if !options.columns.contains(&Column::Source) {
            total.fs_mount = translate!("df-total").into();
        }
        records.push(record(&total, options));
    }
    Value::Array(records)
}

fn record(row: &Row, options: &Options) -> Value {
    let percentage = |fraction: Option<f64>| fraction.map(|x| (100.0 * x).ceil() as u64);
    let mut record = Map::new();
    for column in &options.columns {
        match column {
            Column::Source => record.insert("filesystem", &row.fs_device),
            Column::Size => record.insert("size", row.bytes),
            Column::Used => record.insert("used", row.bytes_used),
            Column::Avail => record.insert("available", row.bytes_avail),
            Column::Pcent => record.insert("use_percent", percentage(row.bytes_usage)),
            Column::Target => record.insert_os("mounted_on", &row.fs_mount),
            Column::Itotal => record.insert("inodes", row.inodes),
            Column::Iused => record.insert("iused", row.inodes_used),
            Column::Iavail => record.insert("ifree", row.inodes_free),
            Column::Ipcent => record.insert("iused_percent", percentage(row.inodes_usage)),
            Column::File => match &row.file {
                Some(file) => record.insert_os("file", file),
                None => record.insert("file", Value::Null),
            },
            Column::Fstype => record.insert("type", &row.fs_type),
        }
    }
    Value::Object(record)
}
