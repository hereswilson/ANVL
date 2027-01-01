; Functions that every program made by llvm.anvl can call. They come behind what start.anvl gives,
; which has the attributes. The runtime of the Rust compiler does the work. Each of these brings
; numbers and texts into the form that it wants.
;
; A text is three words in memory: the address of its bytes, how many they are, and whether they
; have to be given back. The type of a value is an address, where the program has its number.

declare i64 @anvl_argument_low(i64)
declare i64 @anvl_argument_high(i64)
declare i64 @anvl_argument_text()
declare i64 @anvl_owned(i64, i64, i64, i64, i64, i64)
declare void @anvl_numeric(i64, i64, i64, i64, i64, i64, i64, i64, ptr)
declare void @anvl_return_scalar(i64, i64, i64) noreturn
declare void @anvl_return_value(i64, ptr) noreturn
declare void @anvl_panic(i64, i64, i64, ptr, i64) noreturn
declare void @anvl_out_of_memory() noreturn
declare void @llvm.trap()
declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1 immarg)
declare { i8, i1 } @llvm.sadd.with.overflow.i8(i8, i8)
declare { i16, i1 } @llvm.sadd.with.overflow.i16(i16, i16)
declare { i32, i1 } @llvm.sadd.with.overflow.i32(i32, i32)
declare { i64, i1 } @llvm.sadd.with.overflow.i64(i64, i64)
declare { i128, i1 } @llvm.sadd.with.overflow.i128(i128, i128)
declare { i8, i1 } @llvm.uadd.with.overflow.i8(i8, i8)
declare { i16, i1 } @llvm.uadd.with.overflow.i16(i16, i16)
declare { i32, i1 } @llvm.uadd.with.overflow.i32(i32, i32)
declare { i64, i1 } @llvm.uadd.with.overflow.i64(i64, i64)
declare { i128, i1 } @llvm.uadd.with.overflow.i128(i128, i128)
declare { i8, i1 } @llvm.ssub.with.overflow.i8(i8, i8)
declare { i16, i1 } @llvm.ssub.with.overflow.i16(i16, i16)
declare { i32, i1 } @llvm.ssub.with.overflow.i32(i32, i32)
declare { i64, i1 } @llvm.ssub.with.overflow.i64(i64, i64)
declare { i128, i1 } @llvm.ssub.with.overflow.i128(i128, i128)
declare { i8, i1 } @llvm.usub.with.overflow.i8(i8, i8)
declare { i16, i1 } @llvm.usub.with.overflow.i16(i16, i16)
declare { i32, i1 } @llvm.usub.with.overflow.i32(i32, i32)
declare { i64, i1 } @llvm.usub.with.overflow.i64(i64, i64)
declare { i128, i1 } @llvm.usub.with.overflow.i128(i128, i128)
declare { i8, i1 } @llvm.smul.with.overflow.i8(i8, i8)
declare { i16, i1 } @llvm.smul.with.overflow.i16(i16, i16)
declare { i32, i1 } @llvm.smul.with.overflow.i32(i32, i32)
declare { i64, i1 } @llvm.smul.with.overflow.i64(i64, i64)
declare { i8, i1 } @llvm.umul.with.overflow.i8(i8, i8)
declare { i16, i1 } @llvm.umul.with.overflow.i16(i16, i16)
declare { i32, i1 } @llvm.umul.with.overflow.i32(i32, i32)
declare { i64, i1 } @llvm.umul.with.overflow.i64(i64, i64)

@empty = private constant [1 x i8] zeroinitializer

define internal void @copy(ptr %to, ptr %from, i64 %size) #1 {
  call void @llvm.memcpy.p0.p0.i64(ptr %to, ptr %from, i64 %size, i1 false)
  ret void
}

; Fill the rest of an array with what its first element has.
define internal void @repeat(ptr %to, i64 %first, i64 %size) #0 {
start:
  br label %more
more:
  %have = phi i64 [ %first, %start ], [ %next, %fill ]
  %done = icmp eq i64 %have, %size
  br i1 %done, label %end, label %fill
fill:
  %left = sub i64 %size, %have
  %less = icmp ult i64 %left, %have
  %count = select i1 %less, i64 %left, i64 %have
  %at = getelementptr i8, ptr %to, i64 %have
  call void @llvm.memcpy.p0.p0.i64(ptr %at, ptr %to, i64 %count, i1 false)
  %next = add i64 %have, %count
  br label %more
end:
  ret void
}

; The number of a step in its function and why it fails, in one number.
define internal void @fail(ptr %function, i64 %why) #2 {
  %first = load i64, ptr %function
  %step = lshr i64 %why, 3
  %place = add i64 %first, %step
  %reason = and i64 %why, 7
  call void @anvl_panic(i64 %place, i64 %reason, i64 0, ptr null, i64 0)
  unreachable
}

define internal void @clause(ptr %function, i64 %step, i64 %clause) #2 {
  %first = load i64, ptr %function
  %place = add i64 %first, %step
  call void @anvl_panic(i64 %place, i64 6, i64 %clause, ptr null, i64 0)
  unreachable
}

define internal void @say(ptr %function, i64 %step, ptr %text) #2 {
  %first = load i64, ptr %function
  %place = add i64 %first, %step
  %bytes = load ptr, ptr %text
  %at = getelementptr i8, ptr %text, i64 8
  %size = load i64, ptr %at
  call void @anvl_panic(i64 %place, i64 0, i64 0, ptr %bytes, i64 %size)
  unreachable
}

define internal { i128, i1 } @number(i64 %operation, i64 %from, i64 %to, i64 %way, i128 %a, i128 %b) #0 {
  %result = alloca [3 x i64], align 16
  %al = trunc i128 %a to i64
  %as = lshr i128 %a, 64
  %ah = trunc i128 %as to i64
  %bl = trunc i128 %b to i64
  %bs = lshr i128 %b, 64
  %bh = trunc i128 %bs to i64
  call void @anvl_numeric(i64 %operation, i64 %from, i64 %to, i64 %way, i64 %al, i64 %ah, i64 %bl, i64 %bh, ptr %result)
  %value = load i128, ptr %result, align 16
  %at = getelementptr i8, ptr %result, i64 16
  %valid = load i64, ptr %at
  %ok = icmp ne i64 %valid, 0
  %half = insertvalue { i128, i1 } undef, i128 %value, 0
  %whole = insertvalue { i128, i1 } %half, i1 %ok, 1
  ret { i128, i1 } %whole
}

; Ask for memory. The answer is a receipt for the next step.
define internal i64 @request(i64 %kind, i64 %size) #0 {
  %receipt = call i64 @anvl_owned(i64 0, i64 %kind, i64 %size, i64 0, i64 0, i64 0)
  %bit = and i64 %receipt, 1
  %refused = icmp eq i64 %bit, 0
  br i1 %refused, label %none, label %good
none:
  call void @anvl_out_of_memory()
  unreachable
good:
  ret i64 %receipt
}

define internal ptr @box(ptr %id, ptr %value) #0 {
  %type = load i64, ptr %id
  %receipt = call i64 @request(i64 0, i64 1)
  %from = ptrtoint ptr %value to i64
  %box = call i64 @anvl_owned(i64 1, i64 %type, i64 %from, i64 %receipt, i64 0, i64 0)
  %at = inttoptr i64 %box to ptr
  ret ptr %at
}

define internal ptr @open(ptr %id, ptr %box) #0 {
  %type = load i64, ptr %id
  %number = ptrtoint ptr %box to i64
  %at = call i64 @anvl_owned(i64 8, i64 %number, i64 %type, i64 0, i64 0, i64 0)
  %content = inttoptr i64 %at to ptr
  ret ptr %content
}

define internal void @close(ptr %id, ptr %box) #0 {
  %type = load i64, ptr %id
  %number = ptrtoint ptr %box to i64
  %done = call i64 @anvl_owned(i64 3, i64 %number, i64 %type, i64 0, i64 0, i64 0)
  ret void
}

define internal void @drop(ptr %id, ptr %value) #0 {
  %type = load i64, ptr %id
  %at = ptrtoint ptr %value to i64
  %done = call i64 @anvl_owned(i64 4, i64 %type, i64 %at, i64 0, i64 0, i64 0)
  ret void
}

; A text that is only a part of the program has nothing to give back.
define internal void @drop_text(ptr %text) #0 {
  %at = getelementptr i8, ptr %text, i64 16
  %owns = load i64, ptr %at
  %none = icmp eq i64 %owns, 0
  br i1 %none, label %end, label %give
give:
  call void @drop(ptr @"id text", ptr %text)
  br label %end
end:
  ret void
}

define internal void @drop_box(ptr %id, ptr %box) #0 {
  %place = alloca ptr
  store ptr %box, ptr %place
  call void @drop(ptr %id, ptr %place)
  ret void
}

define internal void @new_text(ptr %to, i64 %kind, i64 %size, i64 %a, i64 %n, i64 %b, i64 %m) #0 {
  %receipt = call i64 @request(i64 %kind, i64 %size)
  %bytes = call i64 @anvl_owned(i64 2, i64 %a, i64 %n, i64 %b, i64 %m, i64 %receipt)
  store i64 %bytes, ptr %to
  %second = getelementptr i8, ptr %to, i64 8
  store i64 %size, ptr %second
  %third = getelementptr i8, ptr %to, i64 16
  store i64 1, ptr %third
  ret void
}

define internal void @clone_text(ptr %to, ptr %from) #0 {
  %a = load i64, ptr %from
  %at = getelementptr i8, ptr %from, i64 8
  %n = load i64, ptr %at
  call void @new_text(ptr %to, i64 2, i64 %n, i64 %a, i64 %n, i64 0, i64 0)
  ret void
}

define internal void @join_texts(ptr %to, ptr %first, ptr %second) #0 {
  %a = load i64, ptr %first
  %an = getelementptr i8, ptr %first, i64 8
  %n = load i64, ptr %an
  %b = load i64, ptr %second
  %bm = getelementptr i8, ptr %second, i64 8
  %m = load i64, ptr %bm
  %sum = call { i64, i1 } @llvm.uadd.with.overflow.i64(i64 %n, i64 %m)
  %over = extractvalue { i64, i1 } %sum, 1
  br i1 %over, label %none, label %good
none:
  call void @anvl_out_of_memory()
  unreachable
good:
  %size = extractvalue { i64, i1 } %sum, 0
  call void @new_text(ptr %to, i64 4, i64 %size, i64 %a, i64 %n, i64 %b, i64 %m)
  ret void
}

; Result<Box<T>, AllocError> and Result<text, AllocError> both have an i32
; tag and an eight-byte aligned payload. Failure never constructs an object.
define internal void @alloc_error(ptr %to, i32 %reason) #0 {
  %payload = getelementptr i8, ptr %to, i64 8
  store i32 %reason, ptr %payload
  store i32 1, ptr %to
  ret void
}

define internal void @try_box(ptr %to, ptr %drop_id, ptr %id, ptr %value) #0 {
  %receipt = call i64 @anvl_owned(i64 0, i64 1, i64 1, i64 0, i64 0, i64 0)
  %ok = trunc i64 %receipt to i1
  br i1 %ok, label %good, label %failed
failed:
  %owned = icmp ne ptr %drop_id, null
  br i1 %owned, label %discard, label %none
discard:
  call void @drop(ptr %drop_id, ptr %value)
  br label %none
none:
  call void @alloc_error(ptr %to, i32 0)
  ret void
good:
  %type = load i64, ptr %id
  %from = ptrtoint ptr %value to i64
  %box = call i64 @anvl_owned(i64 1, i64 %type, i64 %from, i64 %receipt, i64 0, i64 0)
  %payload = getelementptr i8, ptr %to, i64 8
  store i64 %box, ptr %payload
  store i32 0, ptr %to
  ret void
}

; A missing descriptor means clone. Concatenating an empty text still requests kind 5.
define internal void @try_text(ptr %to, ptr %first, ptr %second) #0 {
entry:
  %a = load i64, ptr %first
  %an = getelementptr i8, ptr %first, i64 8
  %n = load i64, ptr %an
  %clone = icmp eq ptr %second, null
  br i1 %clone, label %length, label %join
join:
  %right = load i64, ptr %second
  %bm = getelementptr i8, ptr %second, i64 8
  %count = load i64, ptr %bm
  br label %length
length:
  %b = phi i64 [ 0, %entry ], [ %right, %join ]
  %m = phi i64 [ 0, %entry ], [ %count, %join ]
  %sum = call { i64, i1 } @llvm.uadd.with.overflow.i64(i64 %n, i64 %m)
  %over = extractvalue { i64, i1 } %sum, 1
  br i1 %over, label %overflow, label %ask
overflow:
  call void @alloc_error(ptr %to, i32 1)
  ret void
ask:
  %size = extractvalue { i64, i1 } %sum, 0
  %kind = select i1 %clone, i64 3, i64 5
  %receipt = call i64 @anvl_owned(i64 0, i64 %kind, i64 %size, i64 0, i64 0, i64 0)
  %ok = trunc i64 %receipt to i1
  br i1 %ok, label %good, label %none
none:
  call void @alloc_error(ptr %to, i32 0)
  ret void
good:
  %bytes = call i64 @anvl_owned(i64 2, i64 %a, i64 %n, i64 %b, i64 %m, i64 %receipt)
  %data = getelementptr i8, ptr %to, i64 8
  %len = getelementptr i8, ptr %to, i64 16
  %owns = getelementptr i8, ptr %to, i64 24
  store i64 %bytes, ptr %data
  store i64 %size, ptr %len
  store i64 1, ptr %owns
  store i32 0, ptr %to
  ret void
}

define internal void @text_of_char(ptr %to, i32 %char) #0 {
  %bytes = alloca [4 x i8]
  %c = zext i32 %char to i64
  %at = ptrtoint ptr %bytes to i64
  %n = call i64 @anvl_owned(i64 11, i64 %c, i64 %at, i64 0, i64 0, i64 0)
  call void @new_text(ptr %to, i64 6, i64 %n, i64 %at, i64 %n, i64 0, i64 0)
  ret void
}

; An Option of the part, or none if there is no such part.
define internal void @slice_text(ptr %to, ptr %text, i64 %from, i64 %end) #0 {
  %a = load i64, ptr %text
  %an = getelementptr i8, ptr %text, i64 8
  %n = load i64, ptr %an
  %last = call i64 @anvl_owned(i64 12, i64 %a, i64 %n, i64 %end, i64 0, i64 0)
  %first = call i64 @anvl_owned(i64 12, i64 %a, i64 %n, i64 %from, i64 0, i64 0)
  %missing = icmp eq i64 %last, -1
  %turned = icmp ugt i64 %first, %last
  %none = or i1 %missing, %turned
  br i1 %none, label %empty, label %some
empty:
  store i32 1, ptr %to
  ret void
some:
  %size = sub i64 %last, %first
  %start = add i64 %a, %first
  %part = getelementptr i8, ptr %to, i64 8
  call void @new_text(ptr %part, i64 8, i64 %size, i64 %start, i64 %size, i64 0, i64 0)
  store i32 0, ptr %to
  ret void
}

define internal i64 @count_chars(ptr %text) #0 {
  %a = load i64, ptr %text
  %an = getelementptr i8, ptr %text, i64 8
  %n = load i64, ptr %an
  %count = call i64 @anvl_owned(i64 6, i64 %a, i64 %n, i64 0, i64 0, i64 0)
  ret i64 %count
}

; The character at this place, or -1 if there is none.
define internal i32 @char_at(ptr %text, i64 %place) #0 {
  %a = load i64, ptr %text
  %an = getelementptr i8, ptr %text, i64 8
  %n = load i64, ptr %an
  %found = call i64 @anvl_owned(i64 7, i64 %a, i64 %n, i64 %place, i64 0, i64 0)
  %char = trunc i64 %found to i32
  ret i32 %char
}

define internal i1 @equal_text(ptr %one, ptr %other) #0 {
  %a = load i64, ptr %one
  %an = getelementptr i8, ptr %one, i64 8
  %n = load i64, ptr %an
  %b = load i64, ptr %other
  %bm = getelementptr i8, ptr %other, i64 8
  %m = load i64, ptr %bm
  %same = call i64 @anvl_owned(i64 5, i64 %a, i64 %n, i64 %b, i64 %m, i64 0)
  %truth = icmp ne i64 %same, 0
  ret i1 %truth
}
