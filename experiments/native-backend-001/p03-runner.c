/* Shared freestanding P03 test adapter. types[] is input-only SSA metadata. */
typedef unsigned long long u64;
_Static_assert(sizeof(u64)==8 && _Alignof(u64)==8 && sizeof(long)==8 && __CHAR_BIT__==8, "P03 ABI");
extern void anvl_p03(const u64*,u64*);
static long call3(long n,long a,long b,long c) {
    long r;
    __asm__ volatile("syscall" : "=a"(r) : "a"(n),"D"(a),"S"(b),"d"(c) : "rcx","r11","memory");
    return r;
}
u64 anvl_run(u64 argc,char **argv) {
    if (argc>1) {
        char mode=argv[1][0];
        if(mode=='o') return call3(2,(long)"/host-secret",0,0)==-1 ? 0 : 3;
        if(mode=='s') return call3(41,2,1,0)==-1 ? 0 : 3;
        if(mode=='f') return call3(57,0,0,0)==-1 ? 0 : 3;
        if(mode=='m') return call3(9,0,4096,0)==-1 ? 0 : 3;
        if(mode=='l') for(;;) __asm__ volatile("");
        if(mode=='w') { char output[1024]={0}; for(;;) if(call3(1,1,(long)output,sizeof(output))<0) return 4; }
        return 2;
    }
    for(u64 count=0;;++count) {
        u64 args[128], out[129], used=0;
        while(used<sizeof(args)) {
            long got=call3(0,0,(long)((char*)args+used),sizeof(args)-used);
            if(got==0) return used==0 ? 0 : 2;
            if(got<0) return 2;
            used+=(u64)got;
        }
        if(count>=64) return 2;
        for(u64 i=0;i<128;++i) if(args[i]>(types[i]==1 ? 255 : types[i]==2 ? 1 : 0)) return 2;
        for(u64 i=0;i<129;++i) out[i]=0;
        anvl_p03(args,out);
        used=0;
        while(used<sizeof(out)) {
            long wrote=call3(1,1,(long)((char*)out+used),sizeof(out)-used);
            if(wrote<=0) return 2;
            used+=(u64)wrote;
        }
    }
}
