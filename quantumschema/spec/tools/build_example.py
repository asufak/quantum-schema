import sys, os, json, hashlib
target, out = sys.argv[1], sys.argv[2]
def sha(b): return hashlib.sha256(b).hexdigest()
def loc(f, a, b):
    lines = open(os.path.join(target, f), 'rb').read().split(b'\n')
    return {"file": f, "line_start": a, "line_end": b, "text_sha256": sha(b'\n'.join(lines[a-1:b]))}
cited = {"src/event.rs","src/config.rs","config.toml","src/repo/postgres_migration.rs","src/repo/sqlite.rs","src/delegation.rs","Cargo.lock"}
files=[]
for d, dn, fn in os.walk(target):
    dn[:] = sorted(x for x in dn if x != '.git')
    for f in sorted(fn):
        p = os.path.join(d, f); rel = os.path.relpath(p, target)
        e = {"path": rel, "sha256": sha(open(p,'rb').read())}
        if rel in cited: e["examined"]="read_part"
        else: e["examined"]="not_examined"; e["reason"]="Hand-written example covering three findings only"
        files.append(e)
files.sort(key=lambda e:e["path"])
tot = {k:0 for k in ["read_full","read_part","searched","skipped","not_examined"]}
for e in files: tot[e["examined"]]+=1
tot["in_scope"]=len(files)
ev_loc = {"text":"E1","meaning":"E3","located":True,"capable_or_observed":"capable"}
ev_tab = {"text":"E3","meaning":"E3","located":False}
PQ = {"ML-DSA-44":(1312,2420),"ML-DSA-65":(1952,3309),"ML-DSA-87":(2592,4627)}
def pg_entry(hexlen):
    n = 8 + (1 if hexlen <= 126 else 4) + hexlen
    return (n + 7)//8*8
def fits(limit, base, per): return (limit + 1 - base)//per
rec = {
 "schema_version":"0.1",
 "method":{"name":"PQ-Trace","version":"0.4"},
 "tool":{"name":"hand-written example","version":"0","data_tables":{"pq_sizes":"annex-c-unverified-2026-12-08","classical_sizes":"annex-b-2026-12-08","default_limits":"annex-a-unverified-2026-12-08","known_types":"draft-0"}},
 "system":{"name":"nostr-rs-relay","revision_kind":"git","revision":"dbf922f5c13b44e96b8509e111a96db37784b9e1"},
 "target":{"algorithm":"ML-DSA-44","also":["ML-DSA-65","ML-DSA-87"]},
 "static_only":True,
 "ledger":{"files":files,"totals":tot},
 "uses":[{"id":"U-1","operation":"Verify event signature","side":"consumer","algorithm":"Schnorr over secp256k1 (BIP-340)","role":"signature","negotiated":"no",
   "package":{"name":"secp256k1","version":"0.21.3","parents":[],"built":"built"},
   "locations":[loc("src/event.rs",360,364)],"evidence":ev_loc}],
 "sites":[
  {"id":"S-1","use":"U-1","object":"signature","location":loc("src/event.rs",360,360),"action":"parse","encoding":"hex","multiplicity":{"per_item":1,"bounded_by":"single"},"evidence":ev_loc},
  {"id":"S-2","use":"U-1","object":"public_key","location":loc("src/config.rs",328,330),"action":"transport","encoding":"hex","multiplicity":{"per_item":1,"collection":"p tags in one event","overhead_per_entry":9,"bounded_by":"bytes"},"evidence":ev_loc},
  {"id":"S-3","use":"U-1","object":"public_key","location":loc("src/repo/postgres_migration.rs",293,298),"action":"index","encoding":"hex","multiplicity":{"per_item":1,"bounded_by":"single"},"enclosing":"primary key of table account","evidence":ev_loc}],
 "constraints":[
  {"id":"C-1","site":"S-1","operator":"exactly","value":128,"unit":"characters","kind":"fixed","source":"known_types_table","table_row":"secp256k1/schnorr::Signature/from_str","table_row_verified":False,"evidence":ev_tab},
  {"id":"C-2","site":"S-2","operator":"at_most","value":262144,"unit":"bytes","kind":"upper_bound","source":"code","location":loc("src/config.rs",328,330),"evidence":ev_loc},
  {"id":"C-3","site":"S-2","operator":"at_most","value":131072,"unit":"bytes","kind":"upper_bound","source":"config","location":loc("config.toml",135,135),"evidence":ev_loc},
  {"id":"C-4","site":"S-3","operator":"at_most","value":2704,"unit":"bytes","kind":"upper_bound","source":"default_limits_table","table_row":"postgresql/btree_index_entry","table_row_verified":False,"evidence":ev_tab}],
 "findings":[
  {"id":"F-1","use":"U-1","site":"S-1","constraints":["C-1"],"impact_class":"I1","summary":"The event signature is parsed into a fixed-size library type; a longer signature is rejected.",
   "sizes":[{"target":t,"constraint":"C-1","before":128,"after":2*s,"unit":"characters","margin":128-2*s,"violated":True} for t,(p,s) in PQ.items()],
   "arithmetic":"Hex doubles the bytes. ML-DSA-44 signature 2,420 bytes x 2 = 4,840 characters. Limit exactly 128. Margin 128 - 4,840 = -4,712.",
   "status":"conditional","lines_to_read":[loc("src/event.rs",360,360)],
   "assumptions":["Known-types row secp256k1/schnorr::Signature/from_str (exactly 64 bytes, 128 hex characters) is not verified against the library at version 0.21.3","Post-quantum sizes come from an Annex C row not yet verified against FIPS 204"],
   "remediating_party":"own_system"},
  {"id":"F-2","use":"U-1","site":"S-2","constraints":["C-2","C-3"],"impact_class":"I13","summary":"The default message size limit in code disagrees with the sample configuration; under either, a list of public keys holds far fewer entries.",
   "sizes":[{"target":t,"constraint":c,"before":fits(lim,160+64+128,9+64),"after":fits(lim,160+2*p+2*s,9+2*p),"unit":"items","margin":fits(lim,160+2*p+2*s,9+2*p)} for t,(p,s) in PQ.items() for c,lim in (("C-2",262144),("C-3",131072))],
   "arithmetic":"Event = 160 framing + key hex + signature hex + N x (9 + key hex) - 1 characters. ML-DSA-44: 7,624 + N x 2,633 - 1 <= 262,144 gives N = 96; <= 131,072 gives N = 46. Today: 352 + N x 73 - 1 gives 3,586 and 1,790.",
   "status":"contradictory","lines_to_read":[loc("src/config.rs",328,330),loc("config.toml",135,135)],
   "assumptions":["Event framing of 160 characters and 9 characters per tag are for a minimal event with only p tags","Post-quantum sizes come from an Annex C row not yet verified against FIPS 204"],
   "remediating_party":"own_system"},
  {"id":"F-3","use":"U-1","site":"S-3","constraints":["C-4"],"impact_class":"I1","summary":"The account table's primary key is the public key as hex text; the index entry approaches or exceeds the database's limit.",
   "sizes":[{"target":t,"constraint":"C-4","before":pg_entry(64),"after":pg_entry(2*p),"unit":"bytes","margin":2704-pg_entry(2*p),"violated":2704-pg_entry(2*p)<0} for t,(p,s) in PQ.items()],
   "arithmetic":"Index entry = 8 header + length prefix (1 up to 126 bytes, else 4) + hex characters, rounded up to a multiple of 8. ML-DSA-44: 8 + 4 + 2,624 = 2,636 -> 2,640. Limit 2,704. Margin +64. ML-DSA-65: 3,920, margin -1,216.",
   "status":"conditional","lines_to_read":[loc("src/repo/postgres_migration.rs",293,298)],
   "assumptions":["Default-limits row postgresql/btree_index_entry (2,704 bytes at the default page size) is not verified","Entry overhead and alignment are recalled, not verified","The key text is not compressed in the index","Post-quantum sizes come from an Annex C row not yet verified against FIPS 204"],
   "remediating_party":"own_system"}],
 "leads":[{"id":"L-1","location":loc("src/repo/sqlite.rs",208,208),"value":64,"unit":"characters","note":"Length check equal to a classical size; not tied to a key or signature by the engine"}],
 "incidental":[{"id":"X-1","location":loc("src/delegation.rs",116,116),"description":"unwrap() directly on a signature parse of external input: a malformed value panics instead of being rejected","evidence":ev_loc}],
 "stops":[{"id":"T-1","use":"U-1","location":loc("src/event.rs",360,360),"reason":"opaque_component","note":"The size accepted by the library type is taken from the known-types table; the library source at the locked version was not read"}],
 "impact_classes":[{"class":"I%d"%i,"state":"checked" if i in (1,2,3,4,13) else "deferred","reason":"Checked for the three example findings only" if i in (1,2,3,4,13) else "Not checked by the engine; for the assessor"} for i in range(1,15)],
 "coverage":{
  "asset_sources":[{"source":"Source code","state":"partly_examined","note":"Six files read in part"},{"source":"Dependencies","state":"partly_examined","note":"Lock file consulted for one package"},{"source":"Observed network traffic and active probing","state":"not_examined","note":"Static only"}],
  "findings_by_status":{"established":0,"provisional":0,"conditional":2,"unresolved":0,"contradictory":1,"no_impact_found":0},
  "incidental_count":1,
  "tools":[{"name":"hand-written example","version":"0","blind_spots":["Covers three findings only","Everything not cited"],"miss_rate":None}],
  "completeness":{"estimate":"Not an assessment: an example of the format.","basis":"Three findings chosen from the pilot"}}}
json.dump(rec, open(out,'w'), indent=2, sort_keys=True); open(out,'a').write('\n')
print("files", len(files), tot)
for f in rec["findings"]:
    print(f["id"], f["status"], [(s["target"],s["constraint"],s["before"],s["after"],s["margin"]) for s in f["sizes"]])
