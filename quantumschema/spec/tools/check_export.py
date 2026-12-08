"""Checks a JSON document against a published JSON Schema (draft-04 or draft-07).

    python3 -I spec/tools/check_export.py <schema.json> <document.json>

Written for the schemas of CycloneDX 1.6 and SARIF 2.1.0, which are fetched
by hand and kept outside the repository. It implements the keywords those
schemas use and no others; a keyword it does not know is reported, so that
a schema it cannot fully apply never yields a quiet "VALID". The "format"
keyword (date-time, uri and the like) is not checked, and that is said.

A "$ref" to another file is read from the directory of the schema.
Prints VALID or one line per problem; exits 0, 1 (problems) or 2 (usage).
"""
import json
import os
import re
import sys

APPLIED = {
    "type", "enum", "const", "pattern", "minimum", "maximum", "minLength", "maxLength",
    "minItems", "maxItems", "uniqueItems", "required", "properties", "additionalProperties",
    "items", "additionalItems", "oneOf", "anyOf", "allOf", "if", "then", "else", "$ref",
}
# Read but not rules: annotations, and containers of other schemas.
PASSED_OVER = {
    "description", "title", "$comment", "default", "examples", "deprecated", "meta:enum",
    "$id", "id", "$schema", "definitions",
}
NOT_CHECKED = {"format"}


class Checker:
    def __init__(self, path):
        self.files = {}
        self.root = os.path.abspath(path)
        self.errors = []
        self.unknown = set()
        self.unchecked = set()

    def load(self, path):
        if path not in self.files:
            with open(path, encoding="utf-8") as handle:
                self.files[path] = json.load(handle)
        return self.files[path]

    def resolve(self, ref, base):
        name, _, pointer = ref.partition("#")
        path = os.path.join(os.path.dirname(base), name) if name else base
        node = self.load(path)
        for part in pointer.split("/"):
            if part:
                node = node[part.replace("~1", "/").replace("~0", "~")]
        return node, path

    @staticmethod
    def is_type(value, name):
        if name == "object":
            return isinstance(value, dict)
        if name == "array":
            return isinstance(value, list)
        if name == "string":
            return isinstance(value, str)
        if name == "boolean":
            return isinstance(value, bool)
        if name == "null":
            return value is None
        if name == "integer":
            return isinstance(value, int) and not isinstance(value, bool)
        if name == "number":
            return isinstance(value, (int, float)) and not isinstance(value, bool)
        raise ValueError("type not known: %s" % name)

    def passes(self, value, schema, base):
        """True if value fits schema; problems found on the way are dropped."""
        kept = len(self.errors)
        self.check(value, schema, base, "")
        fits = len(self.errors) == kept
        del self.errors[kept:]
        return fits

    def check(self, value, schema, base, where):
        if schema is True or schema == {}:
            return
        if schema is False:
            self.errors.append("%s: nothing is allowed here" % where)
            return
        for keyword in schema:
            if keyword in NOT_CHECKED:
                self.unchecked.add(keyword)
            elif keyword not in APPLIED and keyword not in PASSED_OVER:
                self.unknown.add(keyword)
        if "$ref" in schema:
            target, path = self.resolve(schema["$ref"], base)
            self.check(value, target, path, where)
            # draft-04 and draft-07 pass over the siblings of $ref
            return
        if "type" in schema:
            names = schema["type"] if isinstance(schema["type"], list) else [schema["type"]]
            if not any(self.is_type(value, name) for name in names):
                self.errors.append("%s: expected %s" % (where, " or ".join(names)))
                return
        if "enum" in schema and value not in schema["enum"]:
            self.errors.append("%s: %r is not one of the allowed values" % (where, value))
        if "const" in schema and value != schema["const"]:
            self.errors.append("%s: must be %r" % (where, schema["const"]))
        if isinstance(value, str):
            if "pattern" in schema and not re.search(schema["pattern"], value):
                self.errors.append("%s: does not match %s" % (where, schema["pattern"]))
            if len(value) < schema.get("minLength", 0):
                self.errors.append("%s: shorter than %d" % (where, schema["minLength"]))
            if "maxLength" in schema and len(value) > schema["maxLength"]:
                self.errors.append("%s: longer than %d" % (where, schema["maxLength"]))
        if isinstance(value, (int, float)) and not isinstance(value, bool):
            if "minimum" in schema and value < schema["minimum"]:
                self.errors.append("%s: below %s" % (where, schema["minimum"]))
            if "maximum" in schema and value > schema["maximum"]:
                self.errors.append("%s: above %s" % (where, schema["maximum"]))
        if isinstance(value, dict):
            for name in schema.get("required", []):
                if name not in value:
                    self.errors.append("%s: %s is missing" % (where, name))
            properties = schema.get("properties", {})
            extra = schema.get("additionalProperties", True)
            for name, inner in value.items():
                if name in properties:
                    self.check(inner, properties[name], base, "%s.%s" % (where, name))
                elif extra is False:
                    self.errors.append("%s: %s is not allowed" % (where, name))
                elif isinstance(extra, dict):
                    self.check(inner, extra, base, "%s.%s" % (where, name))
        if isinstance(value, list):
            if len(value) < schema.get("minItems", 0):
                self.errors.append("%s: fewer than %d items" % (where, schema["minItems"]))
            if "maxItems" in schema and len(value) > schema["maxItems"]:
                self.errors.append("%s: more than %d items" % (where, schema["maxItems"]))
            if schema.get("uniqueItems"):
                seen = [json.dumps(item, sort_keys=True) for item in value]
                if len(set(seen)) != len(seen):
                    self.errors.append("%s: items are not unique" % where)
            items = schema.get("items")
            if isinstance(items, list):
                for index, item in enumerate(value):
                    if index < len(items):
                        self.check(item, items[index], base, "%s[%d]" % (where, index))
                    elif schema.get("additionalItems") is False:
                        self.errors.append("%s[%d]: not allowed" % (where, index))
            elif items is not None:
                for index, item in enumerate(value):
                    self.check(item, items, base, "%s[%d]" % (where, index))
        for inner in schema.get("allOf", []):
            self.check(value, inner, base, where)
        if "anyOf" in schema and not any(self.passes(value, s, base) for s in schema["anyOf"]):
            self.errors.append("%s: fits none of the anyOf forms" % where)
        if "oneOf" in schema:
            fitting = sum(1 for s in schema["oneOf"] if self.passes(value, s, base))
            if fitting != 1:
                self.errors.append("%s: fits %d of the oneOf forms, not 1" % (where, fitting))
        if "if" in schema:
            branch = "then" if self.passes(value, schema["if"], base) else "else"
            if branch in schema:
                self.check(value, schema[branch], base, where)


def main(arguments):
    if len(arguments) != 2:
        print(__doc__)
        return 2
    checker = Checker(arguments[0])
    with open(arguments[1], encoding="utf-8") as handle:
        document = json.load(handle)
    checker.check(document, checker.load(checker.root), checker.root, "$")
    for problem in checker.errors:
        print(problem)
    if checker.unknown:
        print("keywords of the schema this script does not apply: %s" % ", ".join(sorted(checker.unknown)))
    if checker.errors or checker.unknown:
        return 1
    note = " (not checked: %s)" % ", ".join(sorted(checker.unchecked)) if checker.unchecked else ""
    print("VALID" + note)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
