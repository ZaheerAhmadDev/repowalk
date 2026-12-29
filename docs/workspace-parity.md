# Workspace compatibility checks

Each row follows the [migration table](workspace-roadmap.md#2--one-coherent-workspace). Run `cargo test --workspace --locked` at the root. Names below are unique test names or test filters. The [gallery](workspace-gallery.md) shows complete workflows on local examples.

| Surface | Behavior retained | Representative tests |
| --- | --- | --- |
| Atlas and Graph | Full neighbor lists, scoped folders, graph focus in force and layered layouts, history, source links | `large_index_preserves_all_neighbors_and_ranking`, `layered_folder_breadcrumbs_use_the_full_cluster_path`, `search_focus_centers_and_pulses_in_both_graph_layouts`, `camera_and_lens_survive_back_and_forward`, `atlas_accessible_connection_opens_source` |
| Flow and Diagrams | Endpoint picking, waves, feature paths, control flow, types, modules, directory and file links | `flow_endpoint_picking_advances_from_a_to_b_to_the_pair`, `wave_report_layers_counts_cap_and_footer`, `slice_steps_follow_core_order_with_lines_and_depth_badges`, `diagrams::control::`, `diagrams::types::`, `diagrams::modules::`, `diagrams::directory::`, `diagrams::files::` |
| Text and Read | Reading sections, code palette, variables and references, dirty buffers, notes and repository switching | `reading_view_stitches_the_file_sections`, `code_theme_follows_the_active_mode`, `atlas_drill_from_class_to_method_and_trace`, `usage::refs::`, `editor_save_keep_and_discard_round_trip_on_disk`, `switching_repositories_preserves_dirty_tabs_until_commit`, `notes::tests::` |
| Repo 101 and Tour | Entry points, explanations, long tours and resume after a move | `repo_101_links_to_entry_points_beyond_the_preview`, `why_lines_doc_or_callers`, `atlas_tour_navigates_beyond_twenty_and_resets_on_switch`, `layout_survives_moves_but_never_guesses_an_ambiguous_symbol` |
| Search and commands | Keyboard activation, regex fallback, Quick Open, palette and source selection | `keyboard_opens_the_first_symbol_in_each_search_sort_order`, `regex_search_covers_symbols_and_paths_with_literal_fallback`, `quick_open_autofocuses_its_input`, `command_palette_autofocuses_its_input`, `search_opens_resolved_call_site_in_source` |
| Health, metrics and rules | Health state, consistent report totals and failure status for error findings | `health::tests::`, `report_json_aggregates_match_the_emitters`, `report_exits_nonzero_on_error_severity_rule_finding` |
| Panels and assistant | Canvas mode, Escape, pinned filters, inspector, unsent provider changes and two-way source focus | `project_overview_to_inspector_and_saved_filter`, `atlas_source_focus_and_history_preserve_a_dirty_buffer`, `shell_survives_small_windows`. Run `python3 -B scripts/test_ask.py` for stubbed providers. |
| Sessions, themes, exports and CLI | Restore, recents, contrast and motion, PNG structure, text and diagram exports, JSON and warm-cache equivalence | `session_round_trips_through_storage`, `restore_reopens_the_saved_workspace`, `recent_repos_are_deduped_and_capped`, `theme::tests::`, `png_signature_and_chunk_layout`, `graph_mermaid_and_dot_and_svg`, `report_renders_markdown_with_sections`, `report_is_byte_identical_on_a_warm_artifact` |

The parser and artifact checks include `golden_index_matches_fixture`, `golden_rust_cfg`, `golden_python_cfg`, `golden_ts_cfg`, `r27_ts_js_only_tree_reports_nonzero_symbols`, `parse_go::tests::extracts_functions_types_calls_and_imports` and `incremental_edits_renames_deletions_and_additions_match_cold_data`. New workspace bookmark fields have defaults for older sessions. Provider prompts and model output stay out of saved session data.

## Scope and cost

The two comparison maps share the Atlas camera and connector renderer. The existing graph and diagram layouts remain available. The optional provider adapter runs separately. The manifests and lockfile are unchanged from `e92d772`. Verify with `git diff e92d772 HEAD -- Cargo.lock Cargo.toml 'crates/*/Cargo.toml'`. No new Rust libraries were required.

See [scale measurements](scale.md) for the machine-specific results and limitations. A passing suite protects the scenarios listed here. Live model quality, every framework convention and native rendering on other operating systems still require independent evaluation.
