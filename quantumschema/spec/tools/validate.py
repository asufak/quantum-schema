import sys, json, re
schema = json.load(open(sys.argv[1])); rec = json.load(open(sys.argv[2])); errs=[]
def resolve(s):
    while "$ref" in s: s = schema["$defs"][s["$ref"].split("/")[-1]]
    return s
def tyok(v,t):
    return {"object":isinstance(v,dict),"array":isinstance(v,list),"string":isinstance(v,str),"boolean":isinstance(v,bool),
            "integer":isinstance(v,int) and not isinstance(v,bool),"null":v is None}[t]
def check(v,s,path):
    s=resolve(s)
    if "oneOf" in s:
        n=0
        for o in s["oneOf"]:
            save=len(errs); check(v,o,path)
            if len(errs)==save: n+=1
            del errs[save:]
        if n!=1: errs.append(path+": oneOf matched %d"%n)
        return
    if "type" in s and not tyok(v,s["type"]): errs.append(path+": expected "+s["type"]); return
    if "enum" in s and v not in s["enum"]: errs.append(path+": %r not allowed"%(v,))
    if "pattern" in s and isinstance(v,str) and not re.search(s["pattern"],v): errs.append(path+": pattern")
    if "minimum" in s and isinstance(v,int) and v < s["minimum"]: errs.append(path+": below minimum")
    if isinstance(v,dict):
        for r in s.get("required",[]):
            if r not in v: errs.append(path+": missing "+r)
        for k,x in v.items():
            if k in s.get("properties",{}): check(x,s["properties"][k],path+"."+k)
            elif s.get("additionalProperties") is False: errs.append(path+": unexpected "+k)
    if isinstance(v,list) and "items" in s:
        for i,x in enumerate(v): check(x,s["items"],"%s[%d]"%(path,i))
check(rec,schema,"record")
# cross-checks the schema cannot express
t=rec["ledger"]["totals"]; n=len(rec["ledger"]["files"])
if t["in_scope"]!=n or n!=sum(t[k] for k in t if k!="in_scope"): errs.append("ledger totals do not add up")
for k in t:
    if k!="in_scope" and t[k]!=sum(1 for f in rec["ledger"]["files"] if f["examined"]==k): errs.append("ledger total "+k)
for f in rec["ledger"]["files"]:
    if f["examined"] in ("skipped","not_examined") and not f.get("reason"): errs.append("no reason: "+f["path"])
ids={k:{x["id"] for x in rec[k]} for k in ("uses","sites","constraints")}
for s in rec["sites"]:
    if "use" in s and s["use"] not in ids["uses"]: errs.append("site use "+s["id"])
    if "use" not in s and not s.get("basis"): errs.append("site with neither use nor basis "+s["id"])
for c in rec["constraints"]:
    if c["site"] not in ids["sites"]: errs.append("constraint site "+c["id"])
    if c["source"].endswith("_table") and "table_row" not in c: errs.append("table constraint without row "+c["id"])
by={}
for f in rec["findings"]:
    if f["site"] not in ids["sites"] or ("use" in f and f["use"] not in ids["uses"]): errs.append("finding refs "+f["id"])
    for c in f["constraints"]:
        if c not in ids["constraints"]: errs.append("finding constraint "+f["id"])
    if f["status"]=="contradictory" and len(f["constraints"])<2: errs.append("contradiction needs two sides "+f["id"])
    if f["status"]=="conditional" and not f["assumptions"]: errs.append("conditional without assumptions "+f["id"])
    if f["status"]=="provisional" and (f["assumptions"] or not f["lines_to_read"]): errs.append("provisional rule "+f["id"])
    k={"no_impact_found_provisional":"no_impact_found"}.get(f["status"],f["status"]); by[k]=by.get(k,0)+1
for k,v in rec["coverage"]["findings_by_status"].items():
    if by.get(k,0)!=v: errs.append("status count "+k)
if rec["coverage"]["incidental_count"]!=len(rec["incidental"]): errs.append("incidental count")
if sorted(c["class"] for c in rec["impact_classes"])!=sorted("I%d"%i for i in range(1,15)): errs.append("impact classes not all fourteen")
print("VALID" if not errs else "INVALID"); [print(" -",e) for e in errs]
sys.exit(1 if errs else 0)
