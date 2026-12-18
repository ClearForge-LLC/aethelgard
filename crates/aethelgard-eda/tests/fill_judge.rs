//! The fill judge's planted cases (`AET-WO-4423` A3b; the 13 `ci/test-s03-fill.sh` held until
//! A3b, and three more), against the committed `ci/expect/s03-bound-fill.tsv`. The file is the
//! repository's, not this crate's, so it is read at run time and never included (ruled
//! 2026-12-17T22:46Z: a published crate carries no CI file).

use aethelgard_eda::fill::{Facts, Judged, expect, judge};

/// The run's rows and the file's, each a list of fields.
type Rows = Vec<Vec<String>>;

/// The committed file's rows, each with its board.
fn lines() -> Vec<Vec<String>> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../ci/expect/s03-bound-fill.tsv"
    );
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

/// The first `a3` row of `kind` whose last field is `last` (any if empty): its pad.
fn first(kind: &str, last: &str) -> String {
    lines()
        .into_iter()
        .filter(|f| f[0] == "a3" && f[1] == kind && (last.is_empty() || f.last().unwrap() == last))
        .map(|f| f[2].clone())
        .next()
        .unwrap()
}

/// Sets `pad`'s touch rows to `to` (on `board`'s rows when the rows carry one).
fn flip(rows: &mut [Vec<String>], pad: &str, to: &str, board: Option<&str>) {
    let o = usize::from(board.is_some());
    let mut hit = 0;
    for f in rows.iter_mut() {
        if board.is_none_or(|b| f[0] == b) && f[o] == "touch" && f[o + 1] == pad {
            f[o + 4] = to.to_owned();
            hit += 1;
        }
    }
    assert!(hit > 0, "{pad}");
}

/// The judge on a run and a file each planted from the committed file by
/// `edit(run, file)`: `run` is the a3 rows as `check fill` measures them.
fn judged(edit: impl Fn(&mut Rows, &mut Rows)) -> Result<Judged, Vec<String>> {
    let mut file = lines();
    let mut run: Vec<Vec<String>> = file
        .iter()
        .filter(|f| f[0] == "a3")
        .map(|f| f[1..].to_vec())
        .collect();
    edit(&mut run, &mut file);
    let text: String = file.iter().map(|f| f.join("\t") + "\n").collect();
    let by = expect(&text).map_err(|e| vec![e])?;
    let now = Facts::of(&run).map_err(|e| vec![e])?;
    judge(&now, &by["a3"], &by["base"])
}

#[test]
fn the_board_the_file_states_passes_and_its_areas_are_reported_not_gated() {
    let j = judged(|_, _| {}).unwrap();
    let pads: Vec<_> = j.lost.iter().map(|k| k.0.as_str()).collect();
    assert_eq!(pads, ["U32.1", "U33.1"]);
    assert!(j.gained.is_empty() && j.untouched.is_empty());
    judged(|run, _| {
        for f in run.iter_mut().filter(|f| f[0] == "island") {
            f[3] = format!("{}1", f[3]);
        }
    })
    .unwrap();
}

#[test]
fn a_sense_keep_out_on_a_layer_its_pin_is_not_on_passes() {
    let sense = first("sense", "");
    let j = judged(|run, file| {
        file.push(
            ["a3", "sense", &sense, "GND", "B.Cu"]
                .map(str::to_owned)
                .to_vec(),
        );
        run.push(["sense", &sense, "GND", "B.Cu"].map(str::to_owned).to_vec());
    })
    .unwrap();
    assert_eq!(j.untouched, [(sense, "GND".to_owned(), "B.Cu".to_owned())]);
}

/// Each drift the judge exists to catch fails it, by name.
#[test]
fn each_drift_fails_the_judge_by_name() {
    let (other, sense, untouched) = (
        first("touch", "yes"),
        first("sense", ""),
        first("touch", "no"),
    );
    let fails = |what: &str, want: &str, edit: &dyn Fn(&mut Rows, &mut Rows)| {
        let e = judged(edit).expect_err(what).join("\n");
        assert!(e.contains(want), "{what}: {e}");
    };
    fails(
        "a contact the file does not state",
        "touches: the board is not",
        &|run, _| flip(run, &other, "no", None),
    );
    fails(
        "an island the file does not state",
        "islands: the board is not",
        &|run, _| {
            run.push(
                ["island", "GND", "F.Cu", "1.000", "1.0", "1.0"]
                    .map(str::to_owned)
                    .to_vec(),
            );
        },
    );
    fails(
        "a pad the file states untouched, touched",
        "touches: the board is not",
        &|run, _| flip(run, &untouched, "yes", None),
    );
    fails("a pad measured twice", "stated twice", &|run, _| {
        let t = run.iter().find(|f| f[0] == "touch").unwrap().clone();
        run.push(t);
    });
    // the file and the run moved alike: each judgement on its own
    fails(
        "another pad losing its contact",
        "pads whose fill contact is gone",
        &|run, file| {
            flip(file, &other, "no", Some("a3"));
            flip(run, &other, "no", None);
        },
    );
    fails(
        "a sense pin keeping its contact",
        "pads whose fill contact is gone",
        &|run, file| {
            flip(file, &sense, "yes", Some("a3"));
            flip(run, &sense, "yes", None);
        },
    );
    fails(
        "a pad losing contact the board derives no keep-out for",
        "pads whose fill contact is gone",
        &|run, file| {
            file.retain(|f| !(f[0] == "a3" && f[1] == "sense" && f[2] == sense));
            run.retain(|f| !(f[0] == "sense" && f[1] == sense));
        },
    );
    fails(
        "a fill zone keeping its islands",
        "fill zone(s) keeping islands",
        &|run, file| {
            for f in file
                .iter_mut()
                .filter(|f| f[0] == "a3" && f[1] == "mode" && f[2] == "GND")
            {
                f[4] = "2".to_owned();
            }
            for f in run.iter_mut().filter(|f| f[0] == "mode" && f[1] == "GND") {
                f[3] = "2".to_owned();
            }
        },
    );
    fails(
        "filled pads that are not the base's",
        "filled pads are not the base's",
        &|_, file| {
            file.retain(|f| !(f[0] == "base" && f[1] == "touch" && f[2] == other));
        },
    );
    fails(
        "no sense keep-out at all",
        "derive no keep-out",
        &|run, file| {
            file.retain(|f| !(f[0] == "a3" && f[1] == "sense"));
            run.retain(|f| f[0] != "sense");
        },
    );
    fails("no fill zone", "no fill zone", &|run, file| {
        file.retain(|f| !(f[0] == "a3" && f[1] == "mode"));
        run.retain(|f| f[0] != "mode");
    });
    // drift only the file's own equality sees: a fill zone gone (its
    // net and layer keep their other rows), and a keep-out on a layer
    // where the base's fill never touched the pin, so no contact is lost
    fails(
        "a fill zone the file does not state",
        "modes: the board is not",
        &|run, _| run.retain(|f| !(f[0] == "mode" && f[1] == "VDD_3V3")),
    );
    fails(
        "a sense keep-out the file does not state",
        "senses: the board is not",
        &|run, _| {
            run.push(
                ["sense", sense.as_str(), "GND", "B.Cu"]
                    .map(str::to_owned)
                    .to_vec(),
            );
        },
    );
    fails("a mode stated twice", "is stated twice", &|run, _| {
        let m = run.iter().find(|f| f[0] == "mode").unwrap().clone();
        run.push(m);
    });
    fails("a touch neither yes nor no", "not yes or no", &|run, _| {
        flip(run, &other, "maybe", None)
    });
    fails("an unknown row", "an unknown row", &|run, _| {
        run.push(vec!["pour".to_owned()])
    });
}
