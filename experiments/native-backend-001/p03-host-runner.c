/* Private probe transport. Reuse the qualified syscall and denial controls. */
static const unsigned long long types[128]={1};
#define anvl_run anvl_calls_control
#include "p03-runner.c"
#undef anvl_run

static u64 current_row, ordinal;
static int transfer(int writing,void *buffer,u64 size) {
    u64 used=0;
    while(used<size) {
        long got=call3(writing,writing,(long)((char*)buffer+used),size-used);
        if(got==-4) continue; /* EINTR, not an extra syscall. */
        if(got<=0) return 0;
        used+=(u64)got;
    }
    return 1;
}
u64 anvl_trace(u64 argument) {
    u64 request[4]={1,current_row,ordinal++,argument}, response;
    /* No guest request cap: the separate supervisor must reject request 129. */
    if(!transfer(1,request,sizeof(request)) || !transfer(0,&response,8) || response>255) {
        call3(60,2,0,0);
        for(;;) __asm__ volatile("");
    }
    return response;
}
u64 anvl_run(u64 argc,char **argv) {
    if(argc>1) return anvl_calls_control(argc,argv);
    for(current_row=0;;++current_row) {
        u64 args[128], out[131], used=0;
        while(used<sizeof(args)) {
            long got=call3(0,0,(long)((char*)args+used),sizeof(args)-used);
            if(got==-4) continue;
            if(got==0) return used==0 ? 0 : 2;
            if(got<0) return 2;
            used+=(u64)got;
        }
        if(current_row>=64 || args[0]>255) return 2;
        for(u64 i=1;i<128;++i) if(args[i]) return 2;
        for(u64 i=0;i<131;++i) out[i]=0;
        out[1]=current_row;
        ordinal=0;
        anvl_p03(args,out+2);
        if(!transfer(1,out,sizeof(out))) return 2;
    }
}
