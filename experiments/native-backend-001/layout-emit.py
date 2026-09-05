"""Private typed-memory layout emission for the three frozen native routes."""
import importlib

from bridge import canonical
from lower import CONTRACT, require, edges

admit = importlib.import_module("layout-lower")


class Emitter:
    """One bounded lowering with C, LLVM and MLIR syntax; shared logic is explicit."""
    def __init__(self, ssa, route):
        self.ssa, self.route, self.context = ssa, route, admit.validate(ssa)
        self.c, self.llvm = route == "N03", route == "N02"
        self.lines, self.serial, self.types = [],0,{}
        def collect(ty):
            if isinstance(ty,str) or "checked" in ty: return
            self.types[canonical(ty)] = ty
            for child in self.fields(ty): collect(child)
        for _,_,ty in self.context["defs"].values(): collect(ty)
        self.names = {key:"T"+str(i) for i,key in enumerate(sorted(self.types))}
        require(1+sum(3+len(self.fields(t)) for t in self.types.values()) <= 129,"layout query record bound")

    def fields(self,ty):
        if ty == "panic_info": return ["_word"]*2
        if ty == {"checked":"usize"}: return ["_word"]*4
        return admit.fields(ty,self.context["records"])

    def array(self,ty): return ty == "panic_info" or (isinstance(ty,dict) and ("array" in ty or "checked" in ty))

    def bits(self,ty): return {"u8":8,"usize":self.ssa["target_width"],"_word":64,"_bool":1}[ty]

    def type(self,ty):
        if isinstance(ty,str) and ty != "panic_info":
            return {"u8":"u8","usize":"uz","_word":"u64","_bool":"u8"}[ty] if self.c else "i"+str(self.bits(ty))
        if self.c:
            return "P2" if ty == "panic_info" else "K4" if ty == {"checked":"usize"} else self.names[canonical(ty)]
        parts = [self.type(t) for t in self.fields(ty)]
        if self.array(ty): return f"[{len(parts)} x {parts[0]}]" if self.llvm else f"!llvm.array<{len(parts)} x {parts[0]}>"
        return "{ "+", ".join(parts)+" }" if self.llvm else "!llvm.struct<("+", ".join(parts)+")>"

    def fresh(self):
        self.serial += 1
        return ("" if self.c else "%")+"t"+str(self.serial)

    def ref(self,name): return name if self.c else "%"+name

    def constant(self,value,ty="_word"):
        if self.c: return str(value)+"ULL"
        bits = self.bits(ty)
        value = value if value < 1<<(bits-1) else value-(1<<bits)
        if self.llvm: return str(value)
        name = self.fresh()
        self.lines.append(f"{name} = arith.constant {value} : {self.type(ty)}")
        return name

    def cast(self,value,source,dest):
        if self.bits(source) == self.bits(dest): return value
        name = self.fresh()
        if self.c: self.lines.append(f"{self.type(dest)} {name}=({self.type(dest)}){value};")
        else:
            op = "zext" if self.bits(source) < self.bits(dest) else "trunc"
            self.lines.append(f"{name} = {op} {self.type(source)} {value} to {self.type(dest)}" if self.llvm else
                              f"{name} = arith.{'extui' if op == 'zext' else 'trunci'} {value} : {self.type(source)} to {self.type(dest)}")
        return name

    def binary(self,operator,lhs,rhs,ty):
        name = self.fresh()
        if self.c: self.lines.append(f"{self.type(ty)} {name}=({self.type(ty)})({lhs}{'+' if operator == 'add' else '-'}{rhs});")
        else: self.lines.append(f"{name} = {operator} {self.type(ty)} {lhs}, {rhs}" if self.llvm else f"{name} = arith.{operator}i {lhs}, {rhs} : {self.type(ty)}")
        return name

    def compare(self,predicate,lhs,rhs,ty):
        name = self.fresh()
        if self.c: self.lines.append(f"u8 {name}=({lhs}{ {'ult':'<','uge':'>=','eq':'=='}[predicate]}{rhs});")
        else: self.lines.append(f"{name} = icmp {predicate} {self.type(ty)} {lhs}, {rhs}" if self.llvm else f"{name} = arith.cmpi {predicate}, {lhs}, {rhs} : {self.type(ty)}")
        return name

    def allocate(self,name,ty,count=1):
        value = self.ref(name)
        if self.c: self.lines.append(f"{self.type(ty)} {name}"+(f"[{count}]" if count != 1 else "")+";")
        elif self.llvm: self.lines.append(f"{value} = alloca {self.type(ty)}, i64 {count}")
        else: self.lines.append(f"{value} = llvm.alloca {self.constant(count)} x {self.type(ty)} : (i64) -> !llvm.ptr")
        return value

    def gep(self,base,ty,indices):
        name = self.fresh()
        if self.llvm:
            current,parts = ty,[]
            for n,index in enumerate(indices):
                field = n > 0 and not self.array(current)
                parts.append(f"i{32 if field else 64} {index}")
                if n > 0: current = self.fields(current)[index if type(index) is int else 0]
            self.lines.append(f"{name} = getelementptr {self.type(ty)}, ptr {base}, "+", ".join(parts))
        else:
            signature = ", ".join(["!llvm.ptr"]+["i64" for i in indices if type(i) is not int])
            self.lines.append(f"{name} = llvm.getelementptr {base}[{', '.join(map(str,indices))}] : ({signature}) -> !llvm.ptr, {self.type(ty)}")
        return name

    def address(self,base,ty,path=()):
        if not path: return base
        if not self.c: return self.gep(base,ty,[0,*path])
        for index in path:
            base += f"[{index}]" if self.array(ty) else f".f{index}"
            ty = self.fields(ty)[index if type(index) is int else 0]
        return base

    def word_address(self,base,index): return f"{base}[{index}]" if self.c else self.gep(base,"_word",[index])

    def load(self,address,ty):
        name = self.fresh()
        self.lines.append(f"{self.type(ty)} {name}={address};" if self.c else
                          f"{name} = load {self.type(ty)}, ptr {address}, align 1" if self.llvm else
                          f"{name} = llvm.load {address} {{alignment = 1 : i64}} : !llvm.ptr -> {self.type(ty)}")
        return name

    def store(self,address,ty,value):
        if type(value) is int: value = self.constant(value,ty)
        self.lines.append(f"{address}={value};" if self.c else f"store {self.type(ty)} {value}, ptr {address}, align 1" if self.llvm else
                          f"llvm.store {value}, {address} {{alignment = 1 : i64}} : {self.type(ty)}, !llvm.ptr")

    def leaves(self,ty,path=()):
        children = self.fields(ty)
        if not children: return [(path,ty)]
        return [item for i,t in enumerate(children) for item in self.leaves(t,(*path,i))]

    def copy(self,ty,source,source_type,dest,dest_type,source_path=(),dest_path=()):
        for path,leaf in self.leaves(ty):
            value = self.load(self.address(source,source_type,(*source_path,*path)),leaf)
            self.store(self.address(dest,dest_type,(*dest_path,*path)),leaf,value)

    def label(self,name): self.lines.append(name+":;" if self.c else name+":" if self.llvm else "^"+name+":")

    def branch(self,target): self.lines.append(f"goto {target};" if self.c else f"br label %{target}" if self.llvm else f"cf.br ^{target}")

    def conditional(self,condition,yes,no):
        self.lines.append(f"if({condition}) goto {yes}; else goto {no};" if self.c else
                          f"br i1 {condition}, label %{yes}, label %{no}" if self.llvm else f"cf.cond_br {condition}, ^{yes}, ^{no}")

    def end(self): self.lines.append("return;" if self.c else "ret void" if self.llvm else "func.return")

    def instruction(self,inst):
        vid,ty = inst["results"][0]["id"],inst["results"][0]["type"]
        dest,op = self.ref("v"+str(vid)),inst["operation"]
        def source(v): return self.ref("v"+str(v)),self.context["defs"][v][2]
        kind = op["kind"]
        if kind == "constant": self.store(dest,ty,op["value"])
        elif kind == "copy":
            base,t = source(op["value"])
            self.copy(ty,base,t,dest,ty)
        elif kind in ("tuple","array","record"):
            for ordinal,v in zip(op.get("field_ordinals",range(len(op["arguments"]))),op["arguments"]):
                base,t = source(v)
                self.copy(t,base,t,dest,ty,dest_path=(ordinal,))
        elif kind == "field":
            base,t = source(op["arguments"][0])
            self.copy(ty,base,t,dest,ty,source_path=(op["ordinal"],))
        else:
            lhs,lty = source(op["arguments"][0]); rhs,rty = source(op["arguments"][1])
            r = self.load(rhs,rty)
            self.store(self.address(dest,ty,(2,)),"_word",1 if kind == "checked_binary" else 2)
            self.store(self.address(dest,ty,(3,)),"_word",inst["subject"]["node_ordinal"])
            if kind == "checked_binary":
                l = self.load(lhs,lty)
                result = self.binary("add" if op["operator"] == "add" else "sub",l,r,"usize")
                bad = self.compare("ult",result if op["operator"] == "add" else l,l if op["operator"] == "add" else r,"usize")
                self.store(self.address(dest,ty,(0,)),"_word",self.cast(bad,"_bool","_word"))
                self.store(self.address(dest,ty,(1,)),"_word",self.cast(result,"usize","_word"))
            else:
                self.store(self.address(dest,ty,(0,)),"_word",1)
                self.store(self.address(dest,ty,(1,)),"_word",0)
                bad = self.compare("uge",r,self.constant(3,"usize"),"usize")
                self.conditional(bad,"k"+str(vid)+"done","k"+str(vid)+"load")
                self.label("k"+str(vid)+"load")
                index = self.cast(r,"usize","_word")
                result = self.load(self.address(lhs,lty,(index,)),"usize")
                self.store(self.address(dest,ty,(1,)),"_word",self.cast(result,"usize","_word"))
                self.store(self.address(dest,ty,(0,)),"_word",0)
                self.branch("k"+str(vid)+"done")
                self.label("k"+str(vid)+"done")

    def program(self):
        fn,defs = self.context["fn"],self.context["defs"]
        self.lines.append("void anvl_p03(const u64 *args,u64 *out) {" if self.c else "define void @anvl_p03(ptr %args, ptr %out) {\nentry:" if self.llvm else "func.func @anvl_p03(%args: !llvm.ptr, %out: !llvm.ptr) {")
        for vid,(_,_,ty) in sorted(defs.items()): self.allocate("v"+str(vid),ty)
        for i,param in enumerate(fn["blocks"][0]["parameters"]):
            value = self.load(self.word_address(self.ref("args"),i),"_word")
            self.store(self.ref("v"+str(param["id"])),param["type"],self.cast(value,"_word",param["type"]))
        self.branch("b0")
        for block in fn["blocks"]:
            self.label("b"+str(block["id"]))
            for inst in block["instructions"]: self.instruction(inst)
            term = block["terminator"]
            if term["kind"] == "jump": self.branch("e"+str(term["edge"]["id"]))
            elif term["kind"] == "checked_switch":
                base = self.ref("v"+str(term["outcome"]))
                tag = self.load(self.address(base,defs[term["outcome"]][2],(0,)),"_word")
                self.conditional(self.compare("eq",tag,self.constant(0),"_word"),"e"+str(term["success"]["id"]),"e"+str(term["panic"]["id"]))
            else:
                base,ty = self.ref("v"+str(term["value"])),defs[term["value"]][2]
                self.store(self.word_address(self.ref("out"),0),"_word",1 if term["kind"] == "panic" else 0)
                for index,(path,leaf) in enumerate(self.leaves(ty),1):
                    value = self.load(self.address(base,ty,path),leaf)
                    self.store(self.word_address(self.ref("out"),index),"_word",self.cast(value,leaf,"_word"))
                self.end()
        by_id = {b["id"]:b for b in fn["blocks"]}
        for eid,(_,edge) in sorted(self.context["edges"].items()):
            self.label("e"+str(eid))
            for arg,param in zip(edge["arguments"],by_id[edge["target"]]["parameters"]):
                base,ty = self.ref("v"+str(arg["id"])),defs[arg["id"]][2]
                dest = self.ref("v"+str(param["id"]))
                if arg["kind"] == "value": self.copy(param["type"],base,ty,dest,param["type"])
                elif arg["kind"] == "checked_success":
                    value = self.load(self.address(base,ty,(1,)),"_word")
                    self.store(dest,"usize",self.cast(value,"_word","usize"))
                else:
                    for index in (0,1): self.store(self.address(dest,"panic_info",(index,)),"_word",self.load(self.address(base,ty,(index+2,)),"_word"))
            self.branch("b"+str(edge["target"]))
        self.lines.append("}")

    def pointer_integer(self,address):
        name = self.fresh()
        self.lines.append(f"{name} = ptrtoint ptr {address} to i64" if self.llvm else f"{name} = llvm.ptrtoint {address} : !llvm.ptr to i64")
        return name

    def query(self):
        self.lines.append("void anvl_layout(u64 *out) {" if self.c else "define void @anvl_layout(ptr %out) {\nentry:" if self.llvm else "func.func @anvl_layout(%out: !llvm.ptr) {")
        self.store(self.word_address(self.ref("out"),0),"_word",len(self.types))
        cursor = 1
        for index,key in enumerate(sorted(self.types)):
            ty = self.types[key]
            if self.c:
                name = self.type(ty)
                values = [f"sizeof({name})",f"_Alignof({name})",len(self.fields(ty))]
                values += [f"sizeof({self.type(t)})*{i}ULL" if self.array(ty) else f"__builtin_offsetof({name},f{i})" for i,t in enumerate(self.fields(ty))]
            else:
                base = self.allocate("q"+str(index),ty,2)
                start = self.pointer_integer(base)
                size = self.binary("sub",self.pointer_integer(self.gep(base,ty,[1])),start,"_word")
                wrapper = {"tuple":["u8",ty]}
                wrap = self.allocate("w"+str(index),wrapper)
                alignment = self.binary("sub",self.pointer_integer(self.gep(wrap,wrapper,[0,1])),self.pointer_integer(wrap),"_word")
                values = [size,alignment,len(self.fields(ty))]
                values += [self.binary("sub",self.pointer_integer(self.gep(base,ty,[0,i])),start,"_word") for i in range(len(self.fields(ty)))]
            for value in values:
                self.store(self.word_address(self.ref("out"),cursor),"_word",value)
                cursor += 1
        self.end()
        self.lines.append("}")

    def render(self):
        if self.c:
            lines = ["typedef unsigned char u8;","typedef unsigned long long u64;",f"typedef {'unsigned int' if self.bits('usize') == 32 else 'unsigned long long'} uz;",
                     f'_Static_assert(sizeof(u8)==1 && sizeof(u64)==8 && sizeof(uz)=={self.bits("usize")//8} && __CHAR_BIT__==8,"private layout ABI");',"typedef u64 P2[2]; typedef u64 K4[4];"]
            seen = set()
            def declare(ty):
                if isinstance(ty,str) or canonical(ty) in seen: return
                for child in self.fields(ty): declare(child)
                name = self.type(ty)
                if self.array(ty): lines.append(f"typedef {self.type(self.fields(ty)[0])} {name}[{len(self.fields(ty))}];")
                else: lines.append("typedef struct {"+"".join(f"{self.type(t)} f{i};" for i,t in enumerate(self.fields(ty)))+f"}} {name};")
                seen.add(canonical(ty))
            for key in sorted(self.types): declare(self.types[key])
        elif self.llvm: lines = [f'target triple = "{CONTRACT["native_triple"]}"',f'target datalayout = "{CONTRACT["data_layout"]}"']
        else: lines = [f'module attributes {{llvm.target_triple = "{CONTRACT["native_triple"]}", llvm.data_layout = "{CONTRACT["data_layout"]}"}} {{']
        self.program()
        self.query()
        return "\n".join(lines+self.lines+([] if self.c or self.llvm else ["}"]))+"\n"


def lower(ssa, route):
    require(route in ("N01","N02","N03"),"layout native route")
    return Emitter(ssa,route).render()
