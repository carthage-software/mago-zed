use super::*;

fn paint(label: &CodeLabel) -> String {
    label
        .spans
        .iter()
        .map(|span| match span {
            CodeLabelSpan::Literal(span) => {
                span.highlight_name.as_ref().map_or_else(|| span.text.clone(), |name| format!("<{name}:{}>", span.text))
            }
            CodeLabelSpan::CodeRange(_) => unreachable!(),
        })
        .collect()
}

fn text(label: &CodeLabel) -> String {
    label
        .spans
        .iter()
        .map(|span| match span {
            CodeLabelSpan::Literal(span) => span.text.as_str(),
            CodeLabelSpan::CodeRange(_) => unreachable!(),
        })
        .collect()
}

fn complete(kind: CompletionKind, label: &str, detail: Option<&str>, namespace: Option<&str>) -> String {
    let result = completion(label, kind, detail.unwrap_or_default(), namespace.unwrap_or_default()).unwrap();
    assert_eq!(&text(&result)[result.filter_range.start as usize..result.filter_range.end as usize], label);
    paint(&result)
}

#[test]
fn a_method_shows_its_name_once_and_then_its_signature() {
    assert_eq!(
        complete(CompletionKind::Method, "area", Some("area(float $scale = 1.0): float"), None),
        "<function.method:area>(<type.builtin:float> <variable:$scale> = <number:1.0>): <type.builtin:float>"
    );
}

#[test]
fn constants_show_their_namespace_and_never_repeat_their_name() {
    assert_eq!(complete(CompletionKind::Constant, "DATE_ATOM", Some("DATE_ATOM"), None), "<constant:DATE_ATOM>");
    assert_eq!(complete(CompletionKind::Constant, "FLAG", Some(r"ast\flags\FLAG"), None), r"<constant:FLAG> ast\flags");
    assert_eq!(complete(CompletionKind::EnumMember, "Hearts", None, None), "<constant:Hearts>");
}

#[test]
fn class_likes_show_their_namespace_unless_it_is_global() {
    assert_eq!(complete(CompletionKind::Class, "Circle", None, Some(r"App\Geometry")), r"<type:Circle> App\Geometry");
    assert_eq!(complete(CompletionKind::Interface, "Countable", None, Some("\\")), "<type:Countable>");
    assert_eq!(complete(CompletionKind::Enum, "Suit", None, None), "<type:Suit>");
}

#[test]
fn properties_and_arguments_show_their_type() {
    assert_eq!(
        complete(CompletionKind::Field, "inner", Some("Shape|null"), None),
        "<property:inner>: <type:Shape>|<constant.builtin:null>"
    );
    assert_eq!(
        complete(CompletionKind::Field, "$items", Some("non-empty-list<int>"), None),
        "<property:$items>: <type.builtin:non-empty-list><<type.builtin:int>>"
    );
    assert_eq!(
        complete(CompletionKind::Field, "list", Some("list<int>"), None),
        "<property:list>: <type.builtin:list><<type.builtin:int>>"
    );
    assert_eq!(
        complete(CompletionKind::Variable, "scale:", Some("float $scale = 1.0"), None),
        "<variable.parameter:scale:> <type.builtin:float> <variable:$scale> = <number:1.0>"
    );
}

#[test]
fn variables_and_keywords_are_coloured() {
    assert_eq!(complete(CompletionKind::Variable, "$circle", None, None), "<variable:$circle>");
    assert_eq!(complete(CompletionKind::Variable, "$this", None, None), "<variable.builtin:$this>");
    assert_eq!(complete(CompletionKind::Keyword, "return", None, None), "<keyword:return>");
}

#[test]
fn other_kinds_keep_the_default_label() {
    assert!(completion("foreach", CompletionKind::Snippet, "", "").is_none());
}

#[test]
fn long_signatures_drop_their_parameter_types() {
    let shorten = |detail: &str| {
        let name = &detail[..detail.find('(').unwrap()];
        text(&completion(name, CompletionKind::Function, detail, "").unwrap())
    };

    assert_eq!(
        shorten(
            "str_replace(array<array-key, Stringable|null|scalar>|string $search, array<array-key, string>|string $replace, string $subject, &$count = null): ($subject is string ? string : list<string>)"
        ),
        "str_replace($search, $replace, $subject, &$count = null)"
    );
    assert_eq!(
        shorten(
            "implode_everything(string $separator = ', ', array<string, array{a: int}> $map = ['a' => 1], callable(int, int): int ...$callbacks): string"
        ),
        "implode_everything($separator = ', ', $map = ['a' => 1], ...$callbacks): string"
    );
    assert_eq!(
        shorten("make_circle(float $radius, Suit|null $suit = null): Circle"),
        "make_circle($radius, $suit = null): Circle"
    );
}

#[test]
fn short_or_unusual_signatures_are_kept() {
    assert_eq!(fit("(int $a): int", 13), "(int $a): int");
    assert_eq!(fit("(int $a, string $b", 5), "(int $a, string $b");
    assert_eq!(fit("(int> $a)", 5), "(int> $a)");
    assert_eq!(fit("(a_very_long_thing_without_a_name)", 5), "(a_very_long_thing_without_a_name)");
    assert_eq!(fit("(string $quote = '\\'', int $b)", 5), "($quote = '\\'', $b)");
    assert_eq!(fit("", 0), "");
}

#[test]
fn colouring_keeps_the_text() {
    for source in [
        "",
        "(",
        "$",
        "'open",
        "(string $a = 'é, \"', int $b = PHP_INT_MAX, ?Foo\\Bar $c = null): static",
        "(callable(V): U)|(callable(V, S): U)|null $callback",
        "($value is non-empty-array<array-key, mixed> ? positive-int : non-negative-int)",
        "float $été = 1.5e3, &...$rest",
    ] {
        for (end, _) in source.char_indices().chain([(source.len(), ' ')]) {
            let label =
                CodeLabel { code: String::new(), spans: colour(&source[..end]), filter_range: (0..0_usize).into() };
            assert_eq!(text(&label), source[..end]);
            fit(&source[..end], 0);
        }
    }

    let paint_type =
        |source| paint(&CodeLabel { code: String::new(), spans: colour(source), filter_range: (0..0_usize).into() });
    assert_eq!(
        paint_type("(int $a = PHP_INT_MAX, PDO $b)"),
        "(<type.builtin:int> <variable:$a> = <constant:PHP_INT_MAX>, <type:PDO> <variable:$b>)"
    );
    assert_eq!(
        paint_type("($a is T ? int : 'x')"),
        "(<variable:$a> <keyword:is> <type:T> ? <type.builtin:int> : <string:'x'>)"
    );
}

fn find(kind: SymbolKind, name: &str) -> String {
    let result = symbol(&Symbol { kind, name: name.to_owned() }).unwrap();
    assert_eq!(&text(&result)[result.filter_range.start as usize..result.filter_range.end as usize], name);
    paint(&result)
}

#[test]
fn symbols_dim_their_namespace_and_colour_the_member() {
    assert_eq!(find(SymbolKind::Class, r"App\Geometry\Circle"), r"<comment:App\Geometry\><type:Circle>");
    assert_eq!(find(SymbolKind::Function, r"App\make"), r"<comment:App\><function:make>()");
    assert_eq!(find(SymbolKind::Function, "make"), "<function:make>()");
    assert_eq!(find(SymbolKind::Method, r"App\Circle::area"), r"<comment:App\><type:Circle>::<function.method:area>()");
    assert_eq!(find(SymbolKind::Property, "Circle::$count"), "<type:Circle>::<property:$count>");
    assert_eq!(find(SymbolKind::EnumMember, r"App\Suit::Hearts"), r"<comment:App\><type:Suit>::<constant:Hearts>");
    assert!(symbol(&Symbol { kind: SymbolKind::Namespace, name: "App".to_owned() }).is_none());
}
