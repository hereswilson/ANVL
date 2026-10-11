// Longest Collatz chain below N: tight integer loops and calls.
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

fn chainLength(start: u64) u64 {
    var n = start;
    var steps: u64 = 0;
    while (n != 1) {
        n = if (n % 2 == 0) n / 2 else 3 * n + 1;
        steps += 1;
    }
    return steps;
}

pub fn main(init: std.process.Init) !void {
    const limit = hide(u64, {{N}});
    var best_start: u64 = 1;
    var best_length: u64 = 0;
    var start: u64 = 1;
    while (start < limit) : (start += 1) {
        const length = chainLength(start);
        if (length > best_length) {
            best_length = length;
            best_start = start;
        }
    }
    try printResult(init.io, best_start);
}
