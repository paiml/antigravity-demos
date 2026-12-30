| function | lines | called by | writes files |
| --- | --- | --- | --- |
| main | 13-42 | - | no |
| do_log | 44-180 | main | yes |
| do_show | 182-339 | main | no |
| do_week | 341-534 | main | no |
| do_best | 536-696 | main | no |
| do_import | 698-829 | main | yes |
| do_purge | 831-952 | main | yes |

| line | code | risk |
| --- | --- | --- |
| 167 | `let mut text = fs::read_to_string(&file).unwrap_or("".to_string());` | If reading fails for any reason other than a missing file, falling back to an empty string causes the subsequent `fs::write` to silently overwrite and destroy the entire workout log. |
| 263 | `dates.swap(b, b + 1);` | Six parallel vectors are swapped manually in three duplicated sort loops, so adding a field or missing one swap silently scrambles data across unrelated workout entries. |
| 300 | `let monday = days - (days + 3) % 7;` | Because this hand-rolled date formula uses Rust's signed `%` remainder and magic epoch constants, a small tweak or a pre-1970 date silently shifts sessions into the wrong week. |
| 524 | `total += weights[k] * sets[k] as f64 * reps[k] as f64;` | Raw `weights[k]` values are summed into `total_kg` without converting `lb` entries to kilograms, so changing or fixing this line alters reported totals and can break callers or tests expecting the current output. |
| 934 | `if dates[k] < before {` | Deleting entries by lexicographical string comparison right before an in-place file overwrite means changing the comparison operator or date format can permanently erase the wrong workout records. |