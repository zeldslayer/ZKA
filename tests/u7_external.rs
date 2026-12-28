//! Estadística externa (Q52). Valores de la tabla de `docs/ENCARGO-U7.md`.

use zka_core::external::{ExternalProfile, Percent, Table, TableBuilder, TableError, Values};
use zka_core::statistics::Family;

fn pattern(text: &str) -> Vec<String> {
    text.chars().map(String::from).collect()
}

fn percentages(rows: &[(&str, &str)], complete: bool) -> Result<Table, TableError> {
    let mut builder = TableBuilder::new(Family::Unigrams, Values::Percentages);
    for (written, value) in rows {
        builder.percent(pattern(written), value.parse().unwrap())?;
    }
    builder.finish(complete)
}

fn counts(rows: &[(&str, u64)], total: Option<u64>, complete: bool) -> Result<Table, TableError> {
    let mut builder = TableBuilder::new(Family::Bigrams, Values::Counts { total });
    for (written, count) in rows {
        builder.count(pattern(written), *count)?;
    }
    builder.finish(complete)
}

/// La fracción en partes por mil, para compararla con lo calculado a mano.
fn per_mille(found: Option<(u128, u128)>) -> Option<u128> {
    found.map(|(part, whole)| {
        assert_eq!(part * 1000 % whole, 0, "{part}/{whole}");
        part * 1000 / whole
    })
}

#[test]
fn percentages_give_their_share_their_coverage_and_nothing_for_what_is_absent() {
    let table = percentages(&[("e", "12.5"), ("t", "9.1")], false).unwrap();
    assert_eq!(per_mille(table.fraction(&pattern("e"))), Some(125));
    assert_eq!(per_mille(table.fraction(&pattern("t"))), Some(91));
    assert_eq!(table.fraction(&pattern("z")), None);
    assert_eq!(per_mille(table.coverage()), Some(216));
    assert!(!table.of_listed());
}

#[test]
fn counts_without_a_total_are_of_what_is_listed() {
    let rows = [("th", 3), ("he", 1)];
    let table = counts(&rows, None, false).unwrap();
    assert_eq!(per_mille(table.fraction(&pattern("th"))), Some(750));
    assert_eq!(per_mille(table.fraction(&pattern("he"))), Some(250));
    assert_eq!(table.fraction(&pattern("zz")), None);
    assert_eq!(table.coverage(), None);
    assert!(table.of_listed());

    let table = counts(&rows, Some(10), false).unwrap();
    assert_eq!(per_mille(table.fraction(&pattern("th"))), Some(300));
    assert_eq!(per_mille(table.fraction(&pattern("he"))), Some(100));
    assert_eq!(per_mille(table.coverage()), Some(400));
    assert!(!table.of_listed());

    let table = counts(&rows, None, true).unwrap();
    assert_eq!(per_mille(table.fraction(&pattern("th"))), Some(750));
    assert_eq!(per_mille(table.fraction(&pattern("zz"))), Some(0));
    assert_eq!(per_mille(table.coverage()), Some(1000));
    assert!(!table.of_listed());

    assert_eq!(
        counts(&rows, Some(3), false),
        Err(TableError::TotalBelowSum { total: 3 })
    );
    assert_eq!(
        counts(&rows, Some(10), true),
        Err(TableError::TotalNotSum { total: 10, sum: 4 })
    );
    assert!(counts(&rows, Some(4), true).is_ok());
}

#[test]
fn a_sum_of_percentages_may_exceed_100_only_by_its_rounding() {
    let rounded = [("a", "33.3"), ("b", "33.3"), ("c", "33.5")];
    let table = percentages(&rounded, false).unwrap();
    assert_eq!(per_mille(table.coverage()), Some(1001));
    let over = [("a", "60"), ("b", "50")];
    assert_eq!(percentages(&over, false), Err(TableError::SumOver100));
    // Tres filas de un decimal admiten hasta 100,15.
    let edge = [("a", "33.3"), ("b", "33.3"), ("c", "33.6")];
    assert_eq!(percentages(&edge, false), Err(TableError::SumOver100));
    // Cada fila pone media unidad de su último decimal: 0,005 + 0,05 + 0,05.
    let uneven = [("a", "33.30"), ("b", "33.3"), ("c", "33.5")];
    assert!(percentages(&uneven, false).is_ok());
}

#[test]
fn percentages_are_exact_decimals() {
    let canonical = |text: &str| text.parse::<Percent>().map(|p| p.to_string()).ok();
    for (written, expected) in [
        ("0", "0"),
        ("100", "100"),
        ("100.000", "100"),
        ("012.50", "12.5"),
        ("0.000000000000000001", "0.000000000000000001"),
        ("33.333333333333333333", "33.333333333333333333"),
    ] {
        assert_eq!(canonical(written).as_deref(), Some(expected), "{written}");
    }
    for wrong in [
        "",
        ".5",
        "5.",
        "100.1",
        "101",
        "-1",
        "+1",
        "1e1",
        "1,5",
        "NaN",
        "0.0000000000000000001",
    ] {
        assert_eq!(canonical(wrong), None, "{wrong}");
    }
}

#[test]
fn a_pattern_has_the_length_of_its_family_and_goes_once() {
    let mut builder = TableBuilder::new(Family::Bigrams, Values::Counts { total: None });
    builder.count(pattern("ab"), 1).unwrap();
    assert_eq!(builder.count(pattern("ab"), 1), Err(TableError::Repeated));
    assert_eq!(
        builder.count(pattern("abc"), 1),
        Err(TableError::WrongLength {
            expected: 2,
            found: 3
        })
    );
    // Cada elemento es un grafema en NFC.
    for wrong in [["ab", "c"], ["e\u{301}", "c"], ["", "c"]] {
        let wrong = wrong.map(String::from).to_vec();
        assert_eq!(builder.count(wrong, 1), Err(TableError::NotAGrapheme));
    }
    assert_eq!(
        builder.count(pattern("cd"), u64::MAX),
        Err(TableError::Overflow)
    );
    let empty = TableBuilder::new(Family::Unigrams, Values::Percentages);
    assert_eq!(empty.finish(false), Err(TableError::NoRows));
}

#[test]
fn a_profile_has_one_table_per_family_in_order() {
    let unigrams = percentages(&[("e", "1")], false).unwrap();
    let bigrams = counts(&[("th", 1)], None, false).unwrap();
    let profile = ExternalProfile::new(
        Some("autor".into()),
        vec![bigrams.clone(), unigrams.clone()],
    )
    .unwrap();
    let families: Vec<Family> = profile.tables().iter().map(Table::family).collect();
    assert_eq!(families, [Family::Unigrams, Family::Bigrams]);
    assert_eq!(profile.source(), Some("autor"));
    assert_eq!(
        ExternalProfile::new(Some(String::new()), vec![unigrams.clone()])
            .unwrap()
            .source(),
        None
    );
    assert_eq!(
        ExternalProfile::new(None, vec![unigrams.clone(), unigrams]),
        Err(TableError::RepeatedFamily(Family::Unigrams))
    );
    assert_eq!(
        ExternalProfile::new(None, Vec::new()),
        Err(TableError::NoRows)
    );
}

mod reading {
    use zka_core::external::{
        read, Kind, Problem, ReadError, ReadOptions, Table, TableError, Values,
    };
    use zka_core::statistics::Family;

    use super::{pattern, per_mille};

    fn tables(text: &str, options: ReadOptions) -> Vec<Table> {
        read(text.as_bytes(), &options).unwrap_or_else(|error| panic!("{text:?}: {error:?}"))
    }

    fn one(text: &str, options: ReadOptions) -> Table {
        let mut found = tables(text, options);
        assert_eq!(found.len(), 1);
        found.remove(0)
    }

    fn refused(text: &str, options: ReadOptions) -> (Option<u64>, Problem) {
        let ReadError { line, problem } = read(text.as_bytes(), &options).expect_err(text);
        (line, problem)
    }

    fn percent() -> ReadOptions {
        ReadOptions {
            values: Some(Kind::Percentages),
            ..ReadOptions::default()
        }
    }

    fn counted() -> ReadOptions {
        ReadOptions {
            values: Some(Kind::Counts),
            ..ReadOptions::default()
        }
    }

    fn listed(table: &Table) -> Vec<(String, u128)> {
        let rows = table.rows().iter();
        rows.map(|(pattern, value)| (pattern.concat(), *value))
            .collect()
    }

    fn counts_of(rows: &[(&str, u128)]) -> Vec<(String, u128)> {
        rows.iter().map(|(p, c)| ((*p).to_owned(), *c)).collect()
    }

    #[test]
    fn a_table_without_header_with_semicolons_and_decimal_commas() {
        let table = one("e;12,5\r\nt;9,1%\r\n\r\n", percent());
        assert_eq!(table.family(), Family::Unigrams);
        assert_eq!(table.values(), Values::Percentages);
        assert_eq!(per_mille(table.fraction(&pattern("e"))), Some(125));
        assert_eq!(per_mille(table.coverage()), Some(216));
    }

    #[test]
    fn the_separator_gives_the_same_columns_and_can_be_fixed() {
        let rows = counts_of(&[("he", 1), ("th", 3)]);
        for text in ["th,3\nhe,1\n", "th;3\nhe;1", "th\t3\nhe\t1\n"] {
            let table = one(text, counted());
            assert_eq!(table.family(), Family::Bigrams);
            assert_eq!(listed(&table), rows, "{text:?}");
        }
        // Con prioridad: tabulador, punto y coma, coma.
        assert_eq!(
            listed(&one(",\t3\n;\t1\n", counted())),
            counts_of(&[(",", 3), (";", 1)])
        );
        assert_eq!(listed(&one(",;3\n", counted())), counts_of(&[(",", 3)]));
        // Lo entrecomillado no cuenta para elegirlo.
        assert_eq!(listed(&one("\";\",3\n", counted())), counts_of(&[(";", 3)]));
        // Fijado, no se mira cuál cuadra.
        let tab = ReadOptions {
            delimiter: Some('\t'),
            ..counted()
        };
        assert_eq!(
            listed(&one("\"\t3\n;\t1\n", tab)),
            counts_of(&[("\"", 3), (";", 1)])
        );
    }

    #[test]
    fn quotes_follow_rfc_4180() {
        let table = one("\"\"\"\",3\n\",\",2\n\"\n\",1\n", counted());
        assert_eq!(listed(&table), counts_of(&[("\n", 1), ("\"", 3), (",", 2)]));
        for text in ["a,1\n\"b,2\n", "a,1\n\"b\"c,2\n"] {
            assert_eq!(
                refused(text, counted()),
                (Some(2), Problem::Quotes),
                "{text:?}"
            );
        }
        // La línea es donde empieza la fila, también tras una de varias.
        let found = refused("\"\n\",1\nb,x\n", counted());
        assert_eq!(found, (Some(3), Problem::NotANumber("x".into())));
    }

    #[test]
    fn the_header_names_the_columns_and_the_kind_of_values() {
        let table = one("count,pattern\n3,th\n1,he\n", ReadOptions::default());
        assert_eq!(listed(&table), counts_of(&[("he", 1), ("th", 3)]));
        assert_eq!(table.values(), Values::Counts { total: None });
        let table = one("pattern;share_percent\ne;12,5\n", ReadOptions::default());
        assert_eq!(table.values(), Values::Percentages);
        // Sin nombre que lo diga, no se adivina.
        for text in ["pattern,n\nth,3\n", "th,3\n"] {
            let found = refused(text, ReadOptions::default());
            assert_eq!(found, (Some(1), Problem::ValuesUnknown), "{text:?}");
        }
        assert_eq!(
            refused("pattern,count\nth,3\n", percent()),
            (Some(1), Problem::ValuesContradict)
        );
        // Columnas por nombre o por número.
        let named = ReadOptions {
            pattern_column: Some("signo".into()),
            value_column: Some("3".into()),
            ..counted()
        };
        let table = one("x,signo,veces\n0,th,3\n", named);
        assert_eq!(listed(&table), counts_of(&[("th", 3)]));
        let numbered = ReadOptions {
            pattern_column: Some("2".into()),
            value_column: Some("1".into()),
            ..counted()
        };
        assert_eq!(listed(&one("3,th\n", numbered)), counts_of(&[("th", 3)]));
        let missing = ReadOptions {
            value_column: Some("veces".into()),
            ..counted()
        };
        assert_eq!(
            refused("pattern,count\nth,3\n", missing),
            (Some(1), Problem::NoColumn("veces".into()))
        );
        assert_eq!(
            refused("th\n", counted()),
            (Some(1), Problem::MissingColumn)
        );
        let columns = Problem::Columns {
            expected: 2,
            found: 1,
        };
        assert_eq!(refused("th,3\nhe\n", counted()), (Some(2), columns));
    }

    #[test]
    fn a_pattern_is_literal_or_protected_or_code_points() {
        let table = one("«a \\u{20}»,1\n\"U+0062 U+0020\",2\nc ,3\n", counted());
        assert_eq!(
            listed(&table),
            counts_of(&[("a ", 1), ("b ", 2), ("c ", 3)])
        );
        assert_eq!(listed(&one(" ,4\n", counted())), counts_of(&[(" ", 4)]));
        // No se cambian las mayúsculas.
        assert_eq!(
            listed(&one("a,1\nA,2\n", counted())),
            counts_of(&[("A", 2), ("a", 1)])
        );
        assert_eq!(
            refused("a,1\n,2\n", counted()),
            (Some(2), Problem::EmptyPattern)
        );
        for wrong in ["«\\u{zz}»", "«ab c»", "«a  b»", "«\\x»", "U+D800"] {
            let found = refused(&format!("{wrong},1\n"), counted());
            assert_eq!(found, (Some(1), Problem::BadPattern), "{wrong}");
        }
    }

    #[test]
    fn a_pattern_repeated_after_normalizing_is_an_error_on_the_second() {
        let found = refused("é,1\ne,2\ne\u{301},3\n", counted());
        assert_eq!(found, (Some(3), Problem::Table(TableError::Repeated)));
    }

    #[test]
    fn the_family_is_given_or_is_that_of_the_length() {
        let found = refused("a,1\nbc,2\n", counted());
        assert_eq!(found, (Some(2), Problem::FamilyNeeded));
        let found = refused("abcd,1\n", counted());
        assert_eq!(found, (Some(1), Problem::FamilyNeeded));
        let skip = ReadOptions {
            family: Some(Family::Skipgrams(1.try_into().unwrap())),
            ..counted()
        };
        let table = one("ab,1\n", skip.clone());
        assert_eq!(table.family(), Family::Skipgrams(1.try_into().unwrap()));
        let wrong = TableError::WrongLength {
            expected: 2,
            found: 1,
        };
        assert_eq!(
            refused("ab,1\nc,2\n", skip),
            (Some(2), Problem::Table(wrong))
        );
        // La columna `family` reparte las filas en tablas.
        let text = "family,pattern,count\nn2,ab,2\nn1,a,3\nn1,b,1\n";
        let found = tables(text, ReadOptions::default());
        let families: Vec<Family> = found.iter().map(Table::family).collect();
        assert_eq!(families, [Family::Unigrams, Family::Bigrams]);
        let only = ReadOptions {
            family: Some(Family::Unigrams),
            ..ReadOptions::default()
        };
        assert_eq!(listed(&one(text, only)), counts_of(&[("a", 3), ("b", 1)]));
        let found = refused("family,pattern,count\nx,a,1\n", ReadOptions::default());
        assert_eq!(found, (Some(2), Problem::UnknownFamily("x".into())));
    }

    #[test]
    fn a_table_exported_by_zka_is_read_back() {
        // La que escribe `stats export` de `banana`.
        let text = "\u{feff}family,pattern,count,windows,share_percent,per_100_graphemes\r\n\
                    n1,«a»,3,6,50.00000000,50.00000000\r\n\
                    n1,«n»,2,6,33.33333333,33.33333333\r\n\
                    n1,«b»,1,6,16.66666667,16.66666667\r\n\
                    n2,«a n»,2,5,40.00000000,33.33333333\r\n";
        let found = tables(text, ReadOptions::default());
        assert_eq!(
            listed(&found[0]),
            counts_of(&[("a", 3), ("b", 1), ("n", 2)])
        );
        assert_eq!(found[0].values(), Values::Counts { total: Some(6) });
        assert_eq!(listed(&found[1]), counts_of(&[("an", 2)]));
        assert_eq!(found[1].values(), Values::Counts { total: Some(5) });
        // Con `percent` se toma la otra columna.
        let found = tables(text, percent());
        assert_eq!(per_mille(found[0].fraction(&pattern("a"))), Some(500));
        // El total que se declare tiene que ser el de las ventanas.
        let other = ReadOptions {
            total: Some(7),
            ..ReadOptions::default()
        };
        assert_eq!(refused(text, other), (Some(2), Problem::TotalDiffers));
    }

    #[test]
    fn a_total_or_completeness_that_does_not_hold_is_refused() {
        let with = |total, complete| ReadOptions {
            total,
            complete,
            ..counted()
        };
        let text = "th,3\nhe,1\n";
        assert_eq!(
            per_mille(one(text, with(Some(10), false)).coverage()),
            Some(400)
        );
        assert!(one(text, with(None, true)).complete());
        let below = Problem::Table(TableError::TotalBelowSum { total: 3 });
        assert_eq!(refused(text, with(Some(3), false)), (Some(2), below));
        let other = Problem::Table(TableError::TotalNotSum { total: 10, sum: 4 });
        assert_eq!(refused(text, with(Some(10), true)), (Some(2), other));
        let both = ReadOptions {
            total: Some(10),
            ..percent()
        };
        assert_eq!(
            refused("a,1\n", both),
            (None, Problem::TotalWithPercentages)
        );
        let over = Problem::Table(TableError::SumOver100);
        assert_eq!(refused("a,60\nb,50\n", percent()), (Some(2), over));
    }

    #[test]
    fn a_value_is_an_integer_or_a_percentage() {
        for (text, options, problem) in [
            ("a,1\nb,1.5\n", counted(), Problem::NotANumber("1.5".into())),
            ("a,1\nb,-1\n", counted(), Problem::NotANumber("-1".into())),
            ("a,1\nb,5%\n", counted(), Problem::NotANumber("5%".into())),
            (
                "a,1\nb,\"1,5\"\n",
                percent(),
                Problem::NotANumber("1,5".into()),
            ),
            ("a;1\nb;101\n", percent(), Problem::PercentRange),
            (
                "a;1\nb;0,0000000000000000001\n",
                percent(),
                Problem::TooManyDecimals,
            ),
        ] {
            assert_eq!(refused(text, options), (Some(2), problem), "{text:?}");
        }
    }

    #[test]
    fn the_encoding_and_the_limits_are_those_asked_for() {
        let utf16: Vec<u8> = "\u{feff}ñ;1\n"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        let found = read(&utf16, &counted()).unwrap();
        assert_eq!(listed(&found[0]), counts_of(&[("ñ", 1)]));
        let found = read(b"a,1\n\xF1,2\n", &counted()).unwrap_err();
        assert_eq!(found.line, Some(2));
        assert!(matches!(found.problem, Problem::Decode(_)), "{found:?}");
        let windows = ReadOptions {
            encoding: zka_core::import::EncodingChoice::Explicit(
                zka_core::import::Encoding::Windows1252,
            ),
            ..counted()
        };
        let found = read(b"\xF1,2\n", &windows).unwrap();
        assert_eq!(listed(&found[0]), counts_of(&[("ñ", 2)]));

        let few = ReadOptions {
            max_rows: 2,
            ..counted()
        };
        assert_eq!(
            refused("a,1\nb,1\nc,1\n", few.clone()),
            (Some(3), Problem::TooManyRows)
        );
        assert!(read(b"pattern,count\na,1\nb,1\n", &few).is_ok());
        let small = ReadOptions {
            max_bytes: 4,
            ..counted()
        };
        assert_eq!(
            refused("a,100\n", small),
            (None, Problem::TooLarge { max_bytes: 4 })
        );
        for empty in ["", "\n\n", "pattern,count\n"] {
            let found = refused(empty, counted());
            assert_eq!(
                found,
                (None, Problem::Table(TableError::NoRows)),
                "{empty:?}"
            );
        }
    }
}
