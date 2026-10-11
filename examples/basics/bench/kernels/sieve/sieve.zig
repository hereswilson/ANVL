// Sieve of Eratosthenes: large array writes and branches.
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

pub fn main(init: std.process.Init) !void {
    const n = hide(usize, {{N}});
    const allocator = std.heap.page_allocator;
    const composite = try allocator.alloc(bool, n);
    defer allocator.free(composite);
    @memset(composite, false);
    var count: u64 = 0;
    var i: usize = 2;
    while (i < n) : (i += 1) {
        if (!composite[i]) {
            count += 1;
            var j = i * i;
            while (j < n) : (j += i) {
                composite[j] = true;
            }
        }
    }
    try printResult(init.io, count);
}
