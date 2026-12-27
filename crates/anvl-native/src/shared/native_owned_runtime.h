#ifndef ANVL_NATIVE_OWNED_RUNTIME_H
#define ANVL_NATIVE_OWNED_RUNTIME_H
/* anvl-native-runtime/1 owned primitives; physical failures after replay are infrastructure failures. */
#define HEAP_MAX 65536u
#define HEAP_SLOTS (HEAP_MAX*2u)
enum owned_primitive {OWN_REQUEST=0,OWN_NEW_BOX=1,OWN_NEW_TEXT=2,OWN_FREE=3,OWN_DROP=4,
                     OWN_TEXT_EQUAL=5,OWN_TEXT_SCALAR_COUNT=6,OWN_TEXT_SCALAR_AT=7,OWN_BOX_ADDRESS=8,
                     OWN_COPY_BYTES=9,OWN_ZERO_BYTES=10,OWN_ENCODE_CHAR=11,OWN_TEXT_OFFSET=12};
/* Arguments: request(operation,extent); box(type,initial,successful receipt);
   text(left,length,right,length,successful receipt); free(pointer,type);
   drop(type,value); equal(left,length,right,length); query(text,length,index);
   offset(text,length,index), or all ones if the text has no such position;
   box address(pointer,type). Constructors consume already verified receipts. */
struct owned_entry {void *pointer;uint64_t type,size,ordinal;unsigned live;};
static struct owned_entry owned_table[HEAP_SLOTS];
static uint64_t owned_created,owned_live,owned_bytes,owned_limit,allocation_ordinal;
static uint64_t local_receipts;
/* Small payloads can outlive the constructing frame. Keep a bounded set in
   the child with stable addresses and the same ownership records as malloc.
   One slot fits a text descriptor or a pair of 128-bit scalars. */
enum { INLINE_SLOTS=8, INLINE_BYTES=32 };
static _Alignas(16) unsigned char owned_inline[INLINE_SLOTS][INLINE_BYTES];
static struct owned_entry inline_entries[INLINE_SLOTS];
static uintptr_t owned_inline_index(const void *pointer) {
    return ((uintptr_t)pointer-(uintptr_t)owned_inline)/INLINE_BYTES;
}
/* Text buffers are immutable until freed. Each cursor remembers the last
   scalar and the byte immediately after it for interleaved forward scans. A
   read far from there starts at a mark instead: the byte offset of scalar 64,
   128 and so on, up to the furthest such read. */
enum { TEXT_CURSORS=4, TEXT_STRIDE=64 };
struct text_cursor {const unsigned char *bytes;uint64_t length,index,after;uint32_t scalar;
                    uint32_t *marks;uint64_t marked,room;};
static struct text_cursor text_cursors[TEXT_CURSORS];
static struct owned_entry *owned_find(const void *pointer,int insert) {
    uint64_t key=(uint64_t)(uintptr_t)pointer;
    key^=key>>33;key*=UINT64_C(0xff51afd7ed558ccd);key^=key>>33;
    unsigned slot=(unsigned)key&(HEAP_SLOTS-1);
    for (unsigned n=0;n<HEAP_SLOTS;++n,slot=(slot+1)&(HEAP_SLOTS-1)) {
        struct owned_entry *entry=owned_table+slot;
        if (entry->pointer==pointer) return entry;
        if (!entry->pointer) {if (insert) return entry;break;}
    }
    infrastructure(30);
}
static const struct anvl_native_type *owned_type(uint64_t id) {
    if (!(id&UINT64_C(0x80000000)) || (id&~UINT64_C(0x80000000))>=anvl_native_type_count) infrastructure(31);
    return anvl_native_types+(id&~UINT64_C(0x80000000));
}
static struct owned_entry *owned_get(const void *pointer,uint64_t type) {
#ifdef ANVL_MINIMAL_WORKER
    /* No owned object can exist in this worker, even for a nested drop. */
    (void)pointer; (void)type;
    infrastructure(32);
#else
    uintptr_t index=owned_inline_index(pointer);
    struct owned_entry *entry=index<INLINE_SLOTS?inline_entries+index:owned_find(pointer,0);
    if (!entry->live || entry->type!=type || entry->pointer!=pointer) infrastructure(32);
    return entry;
#endif
}
static void *owned_allocate(uint64_t type,uint64_t size,uint64_t receipt) {
    if (!(receipt&1) || owned_created>=owned_limit || owned_created>=HEAP_MAX || size>value_limit_bytes-owned_bytes) infrastructure(33);
    if (local_receipts && ((receipt>>1)!=owned_created || allocation_ordinal!=owned_created+1)) infrastructure(35);
    void *pointer=NULL;
    struct owned_entry *entry=NULL;
    if (size<=INLINE_BYTES) {
        for (unsigned i=0;i<INLINE_SLOTS;++i) if (!inline_entries[i].live) {
            pointer=owned_inline[i];entry=inline_entries+i;break;
        }
    }
    if (!entry) {
        pointer=malloc(size?(size_t)size:1);
        if (!pointer) infrastructure(34);
        entry=owned_find(pointer,1);
        if (entry->live) infrastructure(32);
    }
    *entry=(struct owned_entry){pointer,type,size,receipt>>1,1};
    ++owned_created;++owned_live;owned_bytes+=size;
    return pointer;
}
static void owned_free(void *pointer,uint64_t type) {
    struct owned_entry *entry=owned_get(pointer,type);
    for (unsigned i=0;i<TEXT_CURSORS;++i)
        if (text_cursors[i].bytes==pointer) {
            if (text_cursors[i].marks) free(text_cursors[i].marks);
            text_cursors[i]=(struct text_cursor){0};
        }
    entry->live=0;--owned_live;owned_bytes-=entry->size;
    if (owned_inline_index(pointer)>=INLINE_SLOTS) free(pointer);
}
static uint64_t owned_request(uint64_t operation,uint64_t extent) {
    if (operation>8 || operation==7 || allocation_ordinal>UINT64_MAX/2) infrastructure(35);
    put64(report,allocation_ordinal);put32(report+8,(uint32_t)operation);
    put32(report+12,(uint32_t)(operation&1));put64(report+16,extent);
    send_report(24,ALLOC_REQUEST);
    uint32_t length=response(ALLOC_RESPONSE);
    if (length!=16 || get64(report)!=allocation_ordinal || get32(report+8)>1 || get32(report+12)) infrastructure(35);
    uint64_t receipt=(allocation_ordinal<<1)|get32(report+8);
    ++allocation_ordinal;return receipt;
}
static uint64_t text_type(void) {
    static uint64_t cached;
    if (!cached) {
        for (uint64_t i=0;i<anvl_native_type_count;++i) if (anvl_native_types[i].kind==5) {cached=UINT64_C(0x80000000)|i;break;}
        if (!cached) infrastructure(31);
    }
    return cached;
}
/* A null buffer queries the allocation extent before the allocator request. */
static uint64_t encode_char(uint64_t scalar,unsigned char *bytes) {
    if (scalar>0x10ffff||(scalar>=0xd800&&scalar<=0xdfff)) infrastructure(36);
    unsigned width=scalar<0x80?1:scalar<0x800?2:scalar<0x10000?3:4;
    if (bytes) {
        for (unsigned i=width-1;i>0;--i) {
            bytes[i]=(unsigned char)(0x80|(scalar&63));
            scalar>>=6;
        }
        unsigned prefix=width==1?0:width==2?0xc0:width==3?0xe0:0xf0;
        bytes[0]=(unsigned char)(prefix|scalar);
    }
    return width;
}
static struct text_cursor *text_cursor_for(const unsigned char *bytes,uint64_t length) {
    unsigned n=0;
    while (n<TEXT_CURSORS && (text_cursors[n].bytes!=bytes || text_cursors[n].length!=length)) ++n;
    if (n) {
        struct text_cursor recent=n<TEXT_CURSORS?text_cursors[n]:(struct text_cursor){.bytes=bytes,.length=length};
        if (n==TEXT_CURSORS) {
            --n;
#ifndef ANVL_MINIMAL_WORKER
            if (text_cursors[n].marks) free(text_cursors[n].marks);
#endif
        }
        for (;n;--n) text_cursors[n]=text_cursors[n-1];
        text_cursors[0]=recent;
    }
    return text_cursors;
}
/* The offset of the nth scalar after the one at i, or length if there is none.
   Only starts are counted. The scalar found is decoded strictly later. */
static uint64_t text_skip(const unsigned char *bytes,uint64_t length,uint64_t i,uint64_t n) {
#if defined(__SSE2__) || defined(_M_X64)
    while (length-i>=16) {
        __m128i block;
        memcpy(&block,bytes+i,sizeof block);
        /* Continuation bytes are the signed values below -64. */
        unsigned rest=(unsigned)_mm_movemask_epi8(_mm_cmplt_epi8(block,_mm_set1_epi8(-64)));
        unsigned starts=16-(unsigned)__builtin_popcount(rest);
        if (starts>n) break;
        n-=starts;i+=16;
    }
#endif
    for (;i<length;++i) if ((bytes[i]&0xc0)!=0x80 && !n--) return i;
    return length;
}
/* Move (found,i) to the last mark at or before index, if that is nearer. */
static void text_seek(struct text_cursor *cursor,uint64_t index,uint64_t *found,uint64_t *i) {
#ifndef ANVL_MINIMAL_WORKER
    uint64_t page=index/TEXT_STRIDE;
    while (cursor->marked<page) {
        uint64_t last=cursor->marked?cursor->marks[cursor->marked-1]:0;
        uint64_t next=text_skip(cursor->bytes,cursor->length,last,TEXT_STRIDE);
        if (next>=cursor->length||next>UINT32_MAX) break;
        if (cursor->marked==cursor->room) {
            uint64_t room=cursor->room?cursor->room*2:64;
            uint32_t *marks=realloc(cursor->marks,(size_t)(room*sizeof *marks));
            if (!marks) infrastructure(34);
            cursor->marks=marks;cursor->room=room;
        }
        cursor->marks[cursor->marked++]=(uint32_t)next;
    }
    if (page>cursor->marked) page=cursor->marked;
    if (page*TEXT_STRIDE>*found) {*found=page*TEXT_STRIDE;*i=cursor->marks[page-1];}
#else
    (void)cursor;(void)index;(void)found;(void)i;
#endif
}
/* Only the immutable, fully validated input can use this cursor. */
static struct text_cursor entry;
static int text_is_input(const unsigned char *bytes,uint64_t length) {
    return input_descriptor[0] && bytes==(const unsigned char *)(uintptr_t)input_descriptor[0] &&
        length==input_descriptor[1];
}
static uint64_t text_scalar(const unsigned char *bytes,uint64_t length,uint64_t index,int count) {
    /* The entry descriptor is installed only after full validation. Equal
       byte and scalar counts then prove direct indexing is valid ASCII. */
    if (text_is_input(bytes,length)) {
        if (count) return input_scalars;
        if (index>=input_scalars) return UINT32_MAX;
        if (length==input_scalars) return bytes[index];
        /* Keep the byte bounds checked even when the width is known.
           Sequential reads only need the cursor. For seeks, remember the
           byte offset of every 64th scalar up to the furthest seek. A
           scalar start in the bounded START payload always fits in u16. */
        enum { STRIDE=64 };
        static uint16_t checkpoints[65536/STRIDE];
        static unsigned last;
        uint64_t pos=index,offset=entry.after;
        if (!entry.after || index!=entry.index+1) {
            if (entry.after && index==entry.index) return entry.scalar;
            if (length>65536) infrastructure(36);
            uint64_t page=index/STRIDE;
            if (page>last) page=last;
            pos=page*STRIDE;
            offset=checkpoints[page];
        }
        for (;;++pos) {
            if (offset>=length) infrastructure(36);
            const unsigned char *p=bytes+offset;
            unsigned lead=p[0],n=lead<128?1:lead<224?2:lead<240?3:4;
            if (n>length-offset) infrastructure(36);
            offset+=n;
            if (pos!=index) {
                /* pos+1 <= index < input_scalars <= length. */
                if ((pos+1)%STRIDE==0) {
                    last=(unsigned)((pos+1)/STRIDE);
                    checkpoints[last]=(uint16_t)offset;
                }
                continue;
            }
            uint32_t value;
            if (n==1) value=lead;
            else if (n==2) value=(lead&31)<<6 | (p[1]&63);
            else if (n==3) value=(lead&15)<<12 | (p[1]&63)<<6 | (p[2]&63);
            else value=(lead&7)<<18 | (p[1]&63)<<12 | (p[2]&63)<<6 | (p[3]&63);
            entry.index=index;entry.after=offset;entry.scalar=value;
            return value;
        }
    }
    struct text_cursor *cursor=count?NULL:text_cursor_for(bytes,length);
    uint64_t found=0,i=0;
    if (cursor && cursor->after) {
        if (index==cursor->index) return cursor->scalar;
        if (index>cursor->index) {found=cursor->index+1;i=cursor->after;}
    }
    if (cursor && index>found) {
        if (index-found>TEXT_STRIDE) text_seek(cursor,index,&found,&i);
        uint64_t next=text_skip(bytes,length,i,index-found);
        /* Past the end, the loop below stops at the last scalar. */
        if (next<length) {found=index;i=next;}
    }
    while (i<length) {
#if defined(__SSE2__) || defined(_M_X64)
        /* Test four SSE2 vectors with one mask. In a mixed block only
           skip the ASCII prefix. Strict UTF-8 decoding resumes at the
           first high byte, including a lead byte in the final lane. */
        if (bytes[i]<128 && count && length-i>=16) {
            uint64_t base=i;
            while (length-i>=64) {
                __m128i block[4];
                memcpy(block,bytes+i,sizeof block);
                __m128i lo=_mm_or_si128(block[0],block[1]);
                __m128i hi=_mm_or_si128(block[2],block[3]);
                if (_mm_movemask_epi8(_mm_or_si128(lo,hi))) break;
                i+=64;
            }
            while (length-i>=16) {
                __m128i block;
                memcpy(&block,bytes+i,sizeof block);
                unsigned mask=(unsigned)_mm_movemask_epi8(block);
                if (mask) {i+=__builtin_ctz(mask);break;}
                i+=16;
            }
            found+=i-base;
            continue;
        }
#endif
        uint32_t scalar=bytes[i++];unsigned extra;
        if (scalar<128) extra=0;
        else if (scalar>=0xc2&&scalar<=0xdf) {extra=1;scalar&=31;}
        else if (scalar>=0xe0&&scalar<=0xef) {extra=2;scalar&=15;}
        else if (scalar>=0xf0&&scalar<=0xf4) {extra=3;scalar&=7;}
        else {infrastructure(36);}
        if (extra>length-i) infrastructure(36);
        for (unsigned j=0;j<extra;++j) {unsigned next=bytes[i++];if ((next&0xc0)!=0x80) infrastructure(36);scalar=(scalar<<6)|(next&63);}
        if ((extra==1&&scalar<0x80)||(extra==2&&scalar<0x800)||(extra==3&&scalar<0x10000)||scalar>0x10ffff||(scalar>=0xd800&&scalar<=0xdfff)) infrastructure(36);
        if (cursor && (found==index || i==length)) {
            cursor->index=found;cursor->after=i;cursor->scalar=scalar;
            return found==index?scalar:UINT32_MAX;
        }
        ++found;
    }
    return count?found:UINT32_MAX;
}
/* Reading the scalar before a position leaves a cursor just after it. */
static uint64_t text_offset(const unsigned char *bytes,uint64_t length,uint64_t index) {
    if (!index) return 0;
    if (text_scalar(bytes,length,index-1,0)==UINT32_MAX) return UINT64_MAX;
    if (!text_is_input(bytes,length)) return text_cursors[0].after;
    return length==input_scalars?index:entry.after;
}
struct drop_task {uint64_t type,index;unsigned char *bytes;unsigned free_box;};
static struct drop_task drop_tasks[HEAP_MAX+257];
static void owned_drop(uint64_t id,unsigned char *bytes) {
    size_t used=1;drop_tasks[0]=(struct drop_task){id,0,bytes,0};
    while (used) {
        struct drop_task *task=drop_tasks+used-1;
        if (!(task->type&UINT64_C(0x80000000))) {--used;continue;}
        const struct anvl_native_type *type=owned_type(task->type);
        if (task->free_box) {owned_free(task->bytes,task->type);--used;continue;}
        if (type->kind==5) {
            if (get64(task->bytes+16)) owned_free((void *)(uintptr_t)get64(task->bytes),task->type);
            --used;continue;
        }
        if (type->kind==6) {
            unsigned char *pointer=(unsigned char *)(uintptr_t)get64(task->bytes);
            owned_get(pointer,task->type);
            task->free_box=1;task->bytes=pointer;
            if (used==HEAP_MAX+257) infrastructure(37);
            drop_tasks[used++]=(struct drop_task){type->a,0,pointer,0};continue;
        }
        if (type->kind==7) {--used;continue;}
        if (type->kind==3) {
            uint32_t tag=get32(task->bytes);
            if (tag>=type->b||type->a+tag>=anvl_native_field_count) infrastructure(22);
            const struct anvl_native_field *field=anvl_native_fields+type->a+tag;
            if (field->type==UINT64_MAX) {--used;continue;}
            task->type=field->type;task->bytes+=field->offset;continue;
        }
        uint64_t child;unsigned char *pointer;
        if (type->kind==4) {
            if (task->index==type->b) {--used;continue;}
            child=type->a;pointer=task->bytes+task->index++*type->c;
        } else if (type->kind==1||type->kind==2) {
            if (task->index==type->b) {--used;continue;}
            uint64_t field_index=type->a+task->index++;
            if (field_index>=anvl_native_field_count) infrastructure(22);
            const struct anvl_native_field *field=anvl_native_fields+field_index;
            child=field->type;pointer=task->bytes+field->offset;
        } else infrastructure(31);
        if (used==HEAP_MAX+257) infrastructure(37);
        drop_tasks[used++]=(struct drop_task){child,0,pointer,0};
    }
}
static void owned_normal_exit(void) {
    if (owned_live || (local_receipts && owned_created!=allocation_ordinal)) infrastructure(38);
}
static void owned_copy(uint64_t id,unsigned char *to,const unsigned char *from) {
    if (!(id&UINT64_C(0x80000000))) {memcpy(to,from,scalar_bytes(id));return;}
    const struct anvl_native_type *type=owned_type(id);
    if (type->kind>=5&&type->kind<=7) {memcpy(to,from,(size_t)type->size);return;}
    if (type->kind==3) {
        uint32_t tag=get32(from);if (tag>=type->b||type->a+tag>=anvl_native_field_count) infrastructure(22);
        put32(to,tag);const struct anvl_native_field *field=anvl_native_fields+type->a+tag;
        if (field->type!=UINT64_MAX) owned_copy(field->type,to+field->offset,from+field->offset);
    } else if (type->kind==4) {
        for (uint64_t i=0;i<type->b;++i) owned_copy(type->a,to+i*type->c,from+i*type->c);
    } else if (type->kind==1||type->kind==2) {
        if (type->a>anvl_native_field_count||type->b>anvl_native_field_count-type->a) infrastructure(22);
        for (uint64_t i=0;i<type->b;++i) {const struct anvl_native_field *field=anvl_native_fields+type->a+i;owned_copy(field->type,to+field->offset,from+field->offset);}
    } else infrastructure(31);
}
uint64_t anvl_owned(uint64_t op,uint64_t a,uint64_t b,uint64_t c,uint64_t d,uint64_t e) {
#ifdef ANVL_MINIMAL_WORKER
    if (op<=OWN_FREE || op==OWN_BOX_ADDRESS) infrastructure(39);
#endif
    if (op==OWN_TEXT_SCALAR_COUNT||op==OWN_TEXT_SCALAR_AT) return text_scalar((const unsigned char *)(uintptr_t)a,b,c,op==OWN_TEXT_SCALAR_COUNT);
    if (op==OWN_TEXT_OFFSET) return text_offset((const unsigned char *)(uintptr_t)a,b,c);
    if (op==OWN_REQUEST) {
        if (!local_receipts) return owned_request(a,b);
        /* Only infallible requests: Box, Clone, Concat, FromChar and Slice. */
        if (a>8 || (a&1) || allocation_ordinal!=owned_created) infrastructure(35);
        if (allocation_ordinal>=local_receipts) {
            /* The parent must reject this ordinal without issuing a receipt. */
            (void)owned_request(a,b);
            infrastructure(35);
        }
        /* Logical permission only. The constructor still checks and obtains storage. */
        return (allocation_ordinal++<<1)|1;
    }
    if (op==OWN_ENCODE_CHAR) return encode_char(a,(unsigned char *)(uintptr_t)b);
    if (op==OWN_NEW_BOX) {
        const struct anvl_native_type *type=owned_type(a);
        if (type->kind!=6) infrastructure(31);
        uint64_t size=value_size(type->a);void *pointer=owned_allocate(a,size,c);
        memset(pointer,0,(size_t)size);owned_copy(type->a,pointer,(const void *)(uintptr_t)b);return (uint64_t)(uintptr_t)pointer;
    }
    if (op==OWN_NEW_TEXT) {
        if (d>UINT64_MAX-b) infrastructure(33);
        unsigned char *pointer=owned_allocate(text_type(),b+d,e);
        if (b) memcpy(pointer,(const void *)(uintptr_t)a,(size_t)b);
        if (d) memcpy(pointer+b,(const void *)(uintptr_t)c,(size_t)d);
        return (uint64_t)(uintptr_t)pointer;
    }
    if (op==OWN_FREE) {owned_free((void *)(uintptr_t)a,b);return 0;}
    if (op==OWN_DROP) {owned_drop(a,(unsigned char *)(uintptr_t)b);return 0;}
    if (op==OWN_TEXT_EQUAL) return b==d&&(!b||memcmp((const void *)(uintptr_t)a,(const void *)(uintptr_t)c,(size_t)b)==0);
    if (op==OWN_BOX_ADDRESS) {owned_get((const void *)(uintptr_t)a,b);return a;}
    if (op==OWN_COPY_BYTES) {if (c) memmove((void *)(uintptr_t)a,(const void *)(uintptr_t)b,(size_t)c);return 0;}
    if (op==OWN_ZERO_BYTES) {if (b) memset((void *)(uintptr_t)a,0,(size_t)b);return 0;}
    infrastructure(39);
}
#endif
