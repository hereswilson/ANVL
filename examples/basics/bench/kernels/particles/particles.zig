// P particles with signed positions and velocities bouncing inside a
// 10,000 x 10,000 box for S steps: records in arrays, signed arithmetic.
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

const Particle = struct { x: i64, y: i64, vx: i64, vy: i64 };

fn next(seed: i64) i64 {
    return @rem(seed * 1103515245 + 12345, 2147483648);
}

pub fn main(init: std.process.Init) !void {
    const count = hide(usize, {{P}});
    const steps = hide(u64, {{S}});
    const allocator = std.heap.page_allocator;
    const ps = try allocator.alloc(Particle, count);
    defer allocator.free(ps);
    var seed: i64 = 5;
    for (ps) |*p| {
        seed = next(seed);
        const x = @rem(seed, 10000);
        seed = next(seed);
        const y = @rem(seed, 10000);
        seed = next(seed);
        const vx = @rem(seed, 41) - 20;
        seed = next(seed);
        const vy = @rem(seed, 41) - 20;
        p.* = .{ .x = x, .y = y, .vx = vx, .vy = vy };
    }
    var s: u64 = 0;
    while (s < steps) : (s += 1) {
        for (ps) |*p| {
            p.x += p.vx;
            p.y += p.vy;
            if (p.x < 0) {
                p.x = -p.x;
                p.vx = -p.vx;
            }
            if (p.x > 10000) {
                p.x = 20000 - p.x;
                p.vx = -p.vx;
            }
            if (p.y < 0) {
                p.y = -p.y;
                p.vy = -p.vy;
            }
            if (p.y > 10000) {
                p.y = 20000 - p.y;
                p.vy = -p.vy;
            }
        }
    }
    var checksum: i64 = 0;
    for (ps) |p| checksum += p.x * 3 + p.y;
    try printResult(init.io, checksum);
}
