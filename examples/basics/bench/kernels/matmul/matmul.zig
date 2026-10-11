// Naive N x N integer matrix product over flat arrays; returns the sum of the
// product's entries.
const std = @import("std");

/// Prints one value and a newline to stdout (Zig 0.17 API).
fn printResult(io: std.Io, value: anytype) !void {
    var buffer: [64]u8 = undefined;
    const text = try std.fmt.bufPrint(&buffer, "{d}\n", .{value});
    try std.Io.File.stdout().writeStreamingAll(io, text);
}

/// Hides a constant from the optimizer, like Rust's black_box.
fn hide(comptime T: type, value: T) T {
    var storage: T = value;
    return @as(*volatile T, &storage).*;
}

fn lcg(seed: u64) u64 {
    return (seed * 1103515245 + 12345) % 2147483648;
}

pub fn main(init: std.process.Init) !void {
    const n = hide(usize, {{N}});
    const allocator = std.heap.page_allocator;
    const a = try allocator.alloc(u64, n * n);
    defer allocator.free(a);
    const b = try allocator.alloc(u64, n * n);
    defer allocator.free(b);
    var seed: u64 = 9;
    for (a, b) |*x, *y| {
        seed = lcg(seed);
        x.* = seed % 10;
        seed = lcg(seed);
        y.* = seed % 10;
    }
    var total: u64 = 0;
    var row: usize = 0;
    while (row < n) : (row += 1) {
        var col: usize = 0;
        while (col < n) : (col += 1) {
            var cell: u64 = 0;
            var k: usize = 0;
            while (k < n) : (k += 1) {
                cell += a[row * n + k] * b[k * n + col];
            }
            total += cell;
        }
    }
    try printResult(init.io, total);
}
