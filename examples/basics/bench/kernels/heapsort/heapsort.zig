// In-place heapsort of N pseudo-random values; verifies order and returns a
// position-weighted checksum (weights cycle 1..1000).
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

fn siftDown(xs: []u64, start: usize, end: usize) void {
    var root = start;
    while (true) {
        const child = root * 2 + 1;
        if (child > end) break;
        var largest = root;
        if (xs[largest] < xs[child]) largest = child;
        if (child + 1 <= end and xs[largest] < xs[child + 1]) largest = child + 1;
        if (largest == root) break;
        std.mem.swap(u64, &xs[root], &xs[largest]);
        root = largest;
    }
}

pub fn main(init: std.process.Init) !void {
    const n = hide(usize, {{N}});
    const allocator = std.heap.page_allocator;
    const xs = try allocator.alloc(u64, n);
    defer allocator.free(xs);
    var seed: u64 = 42;
    for (xs) |*x| {
        seed = (seed * 1103515245 + 12345) % 2147483648;
        x.* = seed;
    }
    var start = (n - 2) / 2;
    while (true) {
        siftDown(xs, start, n - 1);
        if (start == 0) break;
        start -= 1;
    }
    var end = n - 1;
    while (end > 0) {
        std.mem.swap(u64, &xs[end], &xs[0]);
        end -= 1;
        siftDown(xs, 0, end);
    }
    var checksum: u64 = 0;
    var weight: u64 = 1;
    for (xs, 0..) |x, p| {
        if (p > 0 and xs[p - 1] > x) {
            try printResult(init.io, @as(u64, 0));
            return;
        }
        checksum += x * weight;
        weight = if (weight == 1000) 1 else weight + 1;
    }
    try printResult(init.io, checksum);
}
