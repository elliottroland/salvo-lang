fn t() {
    run("import std/heap\nfn main() {\n    let a = List.new(1, 2)\n    let b = core/list/size(a)\n}\n");
    probe("    let xs = List.mut(1)\n    let _n = Set.empty()");
    run(r#"fn main() { let a = Str.mut("x") }"#);
    let message = "List(1) is not Salvo here";
    let output = "Set()\nList(1, 2)\nMut List(3)\n";
    let at = "an @ in a message\nsize@core.list(x)";
    // "List(2)" in a comment
    let kept = "import not a program";
    let tricky = "a \"quoted\" Map(\"a\": 1)\nfn f() {}";
}
