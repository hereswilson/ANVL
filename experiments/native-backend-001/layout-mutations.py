"""Predeclared valid-but-wrong layout lowerer/adapter faults; no source edits."""
import importlib
import json
import copy

from native import HERE

adapter = importlib.import_module("layout-native")
emit = importlib.import_module("layout-emit")
PLAN = json.loads((HERE/"layout-native-plan.json").read_bytes())
ORIGINAL_RUNNER = adapter.runner_source


class FaultEmitter(emit.Emitter):
    """Narrow test-only changes at the existing emission operations."""
    def __init__(self,ssa,route,fault):
        self.fault,self.hits,self.active,self.querying,self.offset_address = fault,0,None,False,None
        super().__init__(ssa,route)

    def bits(self,ty):
        if ty == "_narrow": return 32
        if self.fault == "widen-usize32-storage" and ty == "usize":
            self.hits += 1
            return 64
        return super().bits(ty)

    def type(self,ty):
        if ty == "_narrow": return "unsigned int" if self.c else "i32"
        return super().type(ty)

    def cast(self,value,source,dest):
        if self.fault == "truncate-usize64" and source == "usize" and dest == "_word":
            self.hits += 1
            return super().cast(super().cast(value,source,"_narrow"),"_narrow",dest)
        return super().cast(value,source,dest)

    def instruction(self,inst):
        self.active = inst["operation"]["kind"]
        try:
            if self.fault == "record-order" and self.active == "record":
                inst = copy.deepcopy(inst)
                inst["operation"]["field_ordinals"] = [2 if i == 0 else 0 if i == 2 else i for i in inst["operation"]["field_ordinals"]]
                self.hits += 1
            elif self.fault == "panic-site" and self.active == "checked_bounds":
                inst = copy.deepcopy(inst)
                assert inst["subject"]["node_ordinal"] == 5
                inst["subject"]["node_ordinal"] = 4
                self.hits += 1
            super().instruction(inst)
        finally: self.active = None

    def compare(self,predicate,lhs,rhs,ty):
        if self.fault in ("omit-carry","omit-underflow") and self.active == "checked_binary" and predicate == "ult" and ty == "usize":
            self.hits += 1
            return self.constant(0,"_bool")
        return super().compare(predicate,lhs,rhs,ty)

    def address(self,base,ty,path=()):
        if self.fault == "zero-array-stride" and self.active == "checked_bounds" and isinstance(ty,dict) and "array" in ty and len(path) == 1 and isinstance(path[0],str):
            path = (0,)
            self.hits += 1
        return super().address(base,ty,path)

    def constant(self,value,ty="_word"):
        if self.fault == "suppress-bounds" and self.active == "checked_bounds" and value == 1 and ty == "_word":
            value = 0
            self.hits += 1
        return super().constant(value,ty)

    def query(self):
        self.querying = True
        try: super().query()
        finally: self.querying = False

    def word_address(self,base,index):
        address = super().word_address(base,index)
        if self.fault == "aggregate-offset" and self.querying and base == self.ref("out") and index == 5:
            self.offset_address = address
        return address

    def store(self,address,ty,value):
        if self.querying and self.offset_address == address and self.fault == "aggregate-offset":
            value = self.binary("add",value,self.constant(1),"_word")
            self.hits += 1
        super().store(address,ty,value)


def inject(ssa,route,fault):
    selected = next((f for f in PLAN["faults"] if f["id"] == fault),None)
    if selected is None or ssa["target_width"] not in selected["widths"] or route not in PLAN["routes"]:
        raise ValueError("unregistered layout fault/width/route")
    runner = ORIGINAL_RUNNER(ssa)
    if fault == "padding-leak":
        needle = "anvl_p03(args,out);"
        if runner.count(needle) != 1: raise ValueError("changed padding-leak adapter seam")
        return emit.Emitter(ssa,route).render(),runner.replace(needle,needle+" out[128]=1;")
    emitter = FaultEmitter(ssa,route,fault)
    text = emitter.render()
    if emitter.hits == 0: raise ValueError("layout fault did not reach its emission seam")
    if fault == "truncate-usize64" and route == "N03":
        text = '_Static_assert(sizeof(unsigned int)==4,"private fault u32 cast");\n'+text
    return text,runner
