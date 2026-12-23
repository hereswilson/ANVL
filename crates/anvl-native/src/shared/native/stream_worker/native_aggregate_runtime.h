#ifndef ANVL_NATIVE_AGGREGATE_RUNTIME_H
#define ANVL_NATIVE_AGGREGATE_RUNTIME_H
/* anvl-native-layouts/1: six little-endian u64 words per aggregate descriptor. */
struct anvl_native_type {uint64_t kind,alignment,size,a,b,c;};
struct anvl_native_field {uint64_t type,offset;};
extern const uint64_t anvl_native_type_count,anvl_native_field_count;
extern const struct anvl_native_type anvl_native_types[];
extern const struct anvl_native_field anvl_native_fields[];
extern const uint64_t anvl_native_function_count,anvl_native_functions[];
static uint64_t value_limit_bytes,value_limit_elements,value_limit_depth;
#ifndef ANVL_FIXED_CSV
static uint32_t function_index(uint64_t pointer) {
    uint64_t low=0,high=anvl_native_function_count;
    while (low<high) {uint64_t mid=low+(high-low)/2;if (anvl_native_functions[mid]<pointer) low=mid+1;else high=mid;}
    if (low==anvl_native_function_count||anvl_native_functions[low]!=pointer||low>UINT32_MAX) infrastructure(40);
    return (uint32_t)low;
}
static uint32_t value_used;
static uint64_t value_bytes,value_elements;


static void value_flush(void) {
    if (value_used) {send_report(value_used,14);value_used=0;}
}
static void value_write(const unsigned char *bytes,uint64_t count) {
    if (count>value_limit_bytes-value_bytes) infrastructure(20);
    value_bytes+=count;
    while (count) {
        uint32_t n=count>FRAME_MAX-value_used?FRAME_MAX-value_used:(uint32_t)count;
        memcpy(report+value_used,bytes,n);value_used+=n;bytes+=n;count-=n;
        if (value_used==FRAME_MAX) value_flush();
    }
}
#endif
static unsigned scalar_bytes(uint64_t type) {
    if (!type) return 0;
    switch (type) {
        case 8:case 16:case 32:case 64:case 128:
        case 0x108:case 0x110:case 0x120:case 0x140:case 0x180:
        case 0x240:case 0x308:case 0x420:case 0x520:case 0x540:
            return (unsigned)(type&255)/8;
        default:infrastructure(21);
    }
}
#ifdef ANVL_FIXED_CSV
#include "native_owned_runtime.h"
#else
static uint64_t value_size(uint64_t id) {
    if (!(id&UINT64_C(0x80000000))) return scalar_bytes(id);
    id&=~UINT64_C(0x80000000);
    if (id>=anvl_native_type_count) infrastructure(21);
    return anvl_native_types[id].size;
}
static void visit_value(uint64_t id,const unsigned char *bytes,uint64_t depth);
#include "native_owned_runtime.h"
static void visit_field(uint64_t member,const unsigned char *bytes,uint64_t size,uint64_t depth) {
    if (member>=anvl_native_field_count) infrastructure(22);
    const struct anvl_native_field *field=anvl_native_fields+member;
    if (field->type==UINT64_MAX) return;
    if (field->offset>size||value_size(field->type)>size-field->offset) infrastructure(22);
    visit_value(field->type,bytes+field->offset,depth);
}
static void visit_value(uint64_t id,const unsigned char *bytes,uint64_t depth) {
    if (depth>value_limit_depth||value_elements==value_limit_elements) infrastructure(23);
    ++value_elements;
    if (!(id&UINT64_C(0x80000000))) {value_write(bytes,scalar_bytes(id));return;}
    uint64_t index=id&~UINT64_C(0x80000000);
    if (index>=anvl_native_type_count) infrastructure(21);
    const struct anvl_native_type *type=anvl_native_types+index;
    if (type->kind==1||type->kind==2) {
        if (type->a>anvl_native_field_count||type->b>anvl_native_field_count-type->a) infrastructure(22);
        for (uint64_t i=0;i<type->b;++i) visit_field(type->a+i,bytes,type->size,depth+1);
    } else if (type->kind==3) {
        if (type->size<4) infrastructure(22);
        uint32_t tag=get32(bytes);
        if (tag>=type->b||type->a>anvl_native_field_count||type->b>anvl_native_field_count-type->a) infrastructure(22);
        unsigned char encoded[4];put32(encoded,tag);value_write(encoded,4);
        visit_field(type->a+tag,bytes,type->size,depth+1);
    } else if (type->kind==4) {
        if (type->b && type->c>type->size/type->b) infrastructure(22);
        for (uint64_t i=0;i<type->b;++i) visit_value(type->a,bytes+i*type->c,depth+1);
    } else if (type->kind==5) {
        uint64_t length=get64(bytes+8);
        unsigned char encoded[8];put64(encoded,length);value_write(encoded,8);
        if (get64(bytes+16)) {
            struct owned_entry *entry=owned_get((const void *)(uintptr_t)get64(bytes),id);
            if (entry->size!=length) infrastructure(32);
        }
        value_write((const unsigned char *)(uintptr_t)get64(bytes),length);
    } else if (type->kind==6) {
        const unsigned char *pointer=(const unsigned char *)(uintptr_t)get64(bytes);
        struct owned_entry *entry=owned_get(pointer,id);
        unsigned char encoded[8];put64(encoded,entry->ordinal);value_write(encoded,8);
        visit_value(type->a,pointer,depth+1);
    } else if (type->kind==7) {
        unsigned char encoded[4];put32(encoded,function_index(get64(bytes)));value_write(encoded,4);
    } else infrastructure(24);
}
_Noreturn void anvl_return_value(uint64_t type,const unsigned char *bytes) {
    put64(report,elapsed_ns());put64(report+8,type);send_report(16,13);
    value_used=0;value_bytes=0;value_elements=0;
    visit_value(type,bytes,1);value_flush();owned_drop(type,(unsigned char *)bytes);owned_normal_exit();send_report(0,15);finish(0);
}
#endif
#endif
