#ifndef ANVL_NATIVE_NUMERIC_H
#define ANVL_NATIVE_NUMERIC_H
#include <limits.h>
#include <math.h>
/* anvl-native-runtime/1 numeric ABI: little-endian limbs plus a validity lane. */
typedef struct { uint64_t lo, hi; } wide;
static wide w_make(uint64_t lo,uint64_t hi) { wide n={lo,hi};return n; }
static int w_zero(wide n) {return !(n.lo|n.hi);}
static int w_cmp(wide a,wide b) {return a.hi!=b.hi?(a.hi>b.hi?1:-1):a.lo!=b.lo?(a.lo>b.lo?1:-1):0;}
static wide w_add(wide a,wide b) {uint64_t lo=a.lo+b.lo;return w_make(lo,a.hi+b.hi+(lo<a.lo));}
static wide w_neg(wide a) {return w_add(w_make(~a.lo,~a.hi),w_make(1,0));}
static wide w_sub(wide a,wide b) {return w_add(a,w_neg(b));}
static wide w_and(wide a,wide b) {return w_make(a.lo&b.lo,a.hi&b.hi);}
static wide w_shl(wide a,unsigned n) {
    if (!n) return a;
    if (n>=128) return w_make(0,0);
    if (n>=64) return w_make(0,a.lo<<(n-64));
    return w_make(a.lo<<n,(a.hi<<n)|(a.lo>>(64-n)));
}
static wide w_shr(wide a,unsigned n) {
    if (!n) return a;
    if (n>=128) return w_make(0,0);
    if (n>=64) return w_make(a.hi>>(n-64),0);
    return w_make((a.lo>>n)|(a.hi<<(64-n)),a.hi>>n);
}
static wide w_mask(unsigned bits) {return bits==128?w_make(UINT64_MAX,UINT64_MAX):bits==64?w_make(UINT64_MAX,0):bits<64?w_make((UINT64_C(1)<<bits)-1,0):w_make(UINT64_MAX,(UINT64_C(1)<<(bits-64))-1);}
static wide w_bit(unsigned n) {return w_shl(w_make(1,0),n);}
static int w_negative(wide n,unsigned bits) {return !w_zero(w_and(n,w_bit(bits-1)));}
static wide w_mul(wide a,wide b,int *overflow) {
    uint32_t x[4]={(uint32_t)a.lo,(uint32_t)(a.lo>>32),(uint32_t)a.hi,(uint32_t)(a.hi>>32)};
    uint32_t y[4]={(uint32_t)b.lo,(uint32_t)(b.lo>>32),(uint32_t)b.hi,(uint32_t)(b.hi>>32)};
    uint32_t product[8]={0};
    for (unsigned i=0;i<4;++i) {
        uint64_t carry=0;
        for (unsigned j=0;j<4;++j) {
            uint64_t word=(uint64_t)x[i]*y[j]+product[i+j]+carry;
            product[i+j]=(uint32_t)word;carry=word>>32;
        }
        product[i+4]=(uint32_t)carry;
    }
    *overflow=(product[4]|product[5]|product[6]|product[7])!=0;
    return w_make((uint64_t)product[0]|((uint64_t)product[1]<<32),(uint64_t)product[2]|((uint64_t)product[3]<<32));
}
/* Index of the highest set bit. Both pinned compilers require a nonzero
   argument to clzll. Treat the all-zero input separately. */
static unsigned w_top(wide n) {
    _Static_assert(ULLONG_MAX==UINT64_MAX,"expected 64-bit unsigned long long");
    if (n.hi) return 127u-(unsigned)__builtin_clzll(n.hi);
    return n.lo?63u-(unsigned)__builtin_clzll(n.lo):0;
}
static wide w_div(wide a,wide b,wide *remainder) {
    /* The caller has checked for zero and taken unsigned magnitudes. */
    if (!a.hi&&!b.hi) {
        *remainder=w_make(a.lo%b.lo,0);
        return w_make(a.lo/b.lo,0);
    }
    wide q={0,0};
    if (w_cmp(a,b)>=0) {
        /* Align the leading bits, then visit only possible quotient bits.
           The aligned divisor fits in 128 bits because its top bit is a's. */
        unsigned shift=w_top(a)-w_top(b);
        wide divisor=w_shl(b,shift);
        for (;;) {
            q=w_shl(q,1);
            if (w_cmp(a,divisor)>=0) {a=w_sub(a,divisor);q.lo|=1;}
            if (!shift) break;
            --shift;
            divisor=w_shr(divisor,1);
        }
    }
    *remainder=a;return q;
}
static int w_fits(wide magnitude,int negative,uint64_t target) {
    unsigned bits=(unsigned)(target&255);int sign=(target&0x700)==0x100;
    wide limit=sign?w_sub(w_bit(bits-1),w_make(negative?0:1,0)):w_mask(bits);
    return (sign||!negative||w_zero(magnitude))&&w_cmp(magnitude,limit)<=0;
}
static uint64_t w_float_bits(wide a,int negative,unsigned precision) {
    if (w_zero(a)) return 0;
    unsigned top=w_top(a);
    unsigned shift=top>=precision?top-(precision-1):0;
    uint64_t significand=w_shr(a,shift).lo;
    if (shift) {
        wide remainder=w_and(a,w_mask(shift)),half=w_bit(shift-1);
        int cmp=w_cmp(remainder,half);
        if (cmp>0||(cmp==0&&(significand&1))) ++significand;
        if (significand==(UINT64_C(1)<<precision)) {significand>>=1;++top;}
    } else significand<<=(precision-1-top);
    unsigned bias=precision==24?127:1023,exponent=top+bias;
    unsigned fraction=precision-1,total=precision==24?32:64;
    if (precision==24&&exponent>=255) {exponent=255;significand=0;}
    return ((uint64_t)negative<<(total-1))|((uint64_t)exponent<<fraction)|(significand&((UINT64_C(1)<<fraction)-1));
}
static double n_float(uint64_t source,wide a) {
    if (source==0x520) {uint32_t bits=(uint32_t)a.lo;float f;memcpy(&f,&bits,4);return f;}
    double d;memcpy(&d,&a.lo,8);return d;
}
static int n_magnitude(double x,wide *magnitude,int *negative) {
    uint64_t bits;memcpy(&bits,&x,8);
    if (!isfinite(x)||trunc(x)!=x) return 0;
    if (x==0) {*negative=0;*magnitude=w_make(0,0);return 1;}
    int exponent=(int)((bits>>52)&2047)-1023;
    if (exponent<0||exponent>127) return 0;
    wide significand=w_make((bits&UINT64_C(0xfffffffffffff))|UINT64_C(0x10000000000000),0);
    *negative=(int)(bits>>63);
    *magnitude=exponent>=52?w_shl(significand,(unsigned)(exponent-52)):w_shr(significand,(unsigned)(52-exponent));
    return 1;
}
static int n_convert(uint64_t source,uint64_t target,uint64_t policy,wide a,wide *result) {
    int source_float=(source&0x700)==0x500,source_signed=(source&0x700)==0x100;
    unsigned source_bits=(unsigned)(source&255);
    int negative=!source_float&&source_signed&&w_negative(a,source_bits);
    wide magnitude=negative?w_and(w_neg(a),w_mask(source_bits)):a;
    if ((target&0x700)==0x500) {
        uint64_t bits;
        if (!source_float) bits=w_float_bits(magnitude,negative,target==0x520?24:53);
        else {
            double x=n_float(source,a);
            if (target==0x520) {float f=(float)x;uint32_t n;memcpy(&n,&f,4);bits=n;}
            else memcpy(&bits,&x,8);
        }
        *result=w_make(bits,0);return 1;
    }
    unsigned target_bits=(unsigned)(target&255);
    if (policy==1) {
        if (negative) a=w_neg(magnitude);
        *result=w_and(a,w_mask(target_bits));return 1;
    }
    double x=0;int finite_magnitude=1;
    if (source_float) {
        x=n_float(source,a);
        if (policy==2||policy==3) x=trunc(x);
        else if (policy==4) x=round(x); /* ANVL ties away from zero. */
        else if (policy==5) x=floor(x);
        else if (policy==6) x=ceil(x);
        finite_magnitude=n_magnitude(x,&magnitude,&negative);
        if (!finite_magnitude) negative=signbit(x)!=0;
    }
    int fits=finite_magnitude&&w_fits(magnitude,negative,target);
    if (target==0x420) fits=finite_magnitude&&!negative&&!magnitude.hi&&magnitude.lo<=0x10ffff&&!(magnitude.lo>=0xd800&&magnitude.lo<=0xdfff);
    if (fits) {*result=w_and(negative?w_neg(magnitude):magnitude,w_mask(target_bits));return 1;}
    if (policy!=2) return 0;
    if (source_float&&isnan(x)) *result=w_make(0,0);
    else if ((target&0x700)==0x100) *result=negative?w_bit(target_bits-1):w_sub(w_bit(target_bits-1),w_make(1,0));
    else *result=negative?w_make(0,0):w_mask(target_bits);
    return 1;
}
void anvl_numeric(uint64_t operation,uint64_t source,uint64_t target,uint64_t policy,
                  uint64_t alo,uint64_t ahi,uint64_t blo,uint64_t bhi,uint64_t *out) {
    wide a=w_make(alo,ahi),b=w_make(blo,bhi),r=w_make(0,0);int valid=1;
    int sign=(source&0x700)==0x100,na=sign&&(a.hi>>63),nb=sign&&(b.hi>>63);
    if (operation==64) valid=n_convert(source,target,policy,a,&r);
    else if (operation==32) {r=w_neg(a);valid=!(a.hi==UINT64_C(0x8000000000000000)&&!a.lo);}
    else if (operation==33) r=w_make(~a.lo,~a.hi);
    else if (operation==0||operation==1) {
        r=operation?w_sub(a,b):w_add(a,b);
        valid=sign?(operation?na==nb||((r.hi>>63)==(unsigned)na):na!=nb||((r.hi>>63)==(unsigned)na)):
            operation?w_cmp(a,b)>=0:w_cmp(r,a)>=0;
    } else if (operation==2) {
        int overflow;wide x=na?w_neg(a):a,y=nb?w_neg(b):b;
        r=w_mul(x,y,&overflow);valid=!overflow&&(!sign||w_fits(r,na!=nb,source));
        if (na!=nb) r=w_neg(r);
    } else if (operation==3||operation==4) {
        valid=!w_zero(b)&&!(sign&&a.hi==UINT64_C(0x8000000000000000)&&!a.lo&&b.lo==UINT64_MAX&&b.hi==UINT64_MAX);
        if (valid) {wide rem;r=w_div(na?w_neg(a):a,nb?w_neg(b):b,&rem);
            if (na!=nb) r=w_neg(r);
            if (operation==4) r=na?w_neg(rem):rem;
        }
    } else if (operation==5) r=w_and(a,b);
    else if (operation==6) r=w_make(a.lo|b.lo,a.hi|b.hi);
    else if (operation==7) r=w_make(a.lo^b.lo,a.hi^b.hi);
    else if (operation==8||operation==9) {
        valid=!b.hi&&b.lo<128;
        if (valid) {unsigned n=(unsigned)b.lo;r=operation==8?w_shl(a,n):w_shr(a,n);
            if (operation==9&&na&&n) {wide mask=w_shl(w_mask(n),128-n);r=w_make(r.lo|mask.lo,r.hi|mask.hi);}
        }
    } else if (operation>=10&&operation<=15) {
        int cmp=sign&&na!=nb?(na?-1:1):w_cmp(a,b);
        r.lo=operation==10?cmp==0:operation==11?cmp!=0:operation==12?cmp<0:operation==13?cmp<=0:operation==14?cmp>0:cmp>=0;
    } else valid=0;
    out[0]=r.lo;out[1]=r.hi;out[2]=(uint64_t)valid;
}
#endif
