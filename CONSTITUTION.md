CONSTITUTION OF THE PRIMITIVES

Status: Ratified on 2026-12-23 by the Owner, D. R. Dison.

This constitution governs the family of repositories under ai-university-aiu on GitHub that hold the AIU primitives, also called tools or utilities. A primitive is a small, free, open source tool that does one checking or recording job and does it in a way that can be inspected.

The family began with six founding tools and may grow, but only through The No-Reinvention Commandment and the roster below. The six founding tools are:

• transform-parity-graph

• feature-lineage-skew-ledger

• artifact-boundary-map

• skew-guard-graph

• canonical-transform-atlas

• operation-fingerprint

Each repository carries a copy of this constitution at its root.

The organization-wide policies in the AIU (Artificial Intelligence University) organization file apply in addition to this constitution.

THE ROSTER

The roster is the list of tools that belong to the family. A tool is on the roster only after the Owner admits it, by a dated entry in the change log below, under The No-Reinvention Commandment.

• Founding tools: the six listed above, built at version 0.1.0.

• Admitted tools: the seven first-wave tools below, admitted by the Owner on 2026-12-24 to be built.

◦ threshold_justification_register, repository threshold-justification-register, admitted 2026-12-24.

◦ cache_key_auditor, repository cache-key-auditor, admitted 2026-12-24.

◦ drift_metric_conformance_suite, repository drift-metric-conformance-suite, admitted 2026-12-24.

◦ portability_lockin_scanner, repository portability-lockin-scanner, admitted 2026-12-24.

◦ degradation_triage_tree, repository degradation-triage-tree, admitted 2026-12-24.

◦ search_run_receipt, repository search-run-receipt, admitted 2026-12-24.

◦ test_set_access_ledger, repository test-set-access-ledger, admitted 2026-12-24.

• Also admitted on 2026-12-24, as the second wave:

◦ effective_config_auditor, repository effective-config-auditor, admitted 2026-12-24.

◦ resume_equivalence_test, repository resume-equivalence-test, admitted 2026-12-24.

◦ retrain_obligation_attestor, repository retrain-obligation-attestor, admitted 2026-12-24.

◦ update_payload_inspector, repository update-payload-inspector, admitted 2026-12-24.

◦ rollback_readiness_checker, repository rollback-readiness-checker, admitted 2026-12-24.

◦ model_import_bom_reconciler, repository model-import-bom-reconciler, admitted 2026-12-24.

◦ serving_config_portability_report, repository serving-config-portability-report, admitted 2026-12-24.

◦ reference_coverage_probe, repository reference-coverage-probe, admitted 2026-12-24.

• Also admitted on 2026-12-24, as the third wave:

◦ accelerator_cost_planner, repository accelerator-cost-planner, admitted 2026-12-24.

◦ conversion_equivalence_gate, repository conversion-equivalence-gate, admitted 2026-12-24.

◦ metric_recompute_verifier, repository metric-recompute-verifier, admitted 2026-12-24.

◦ distributed_training_config_checker, repository distributed-training-config-checker, admitted 2026-12-24.

◦ emissions_report_verifier, repository emissions-report-verifier, admitted 2026-12-24.

◦ fairness_lens_gate, repository fairness-lens-gate, admitted 2026-12-24.

◦ sensitive_column_coverage_gate, repository sensitive-column-coverage-gate, admitted 2026-12-24.

◦ deidentification_utility_diff, repository deidentification-utility-diff, admitted 2026-12-24.

• Tools that have only been proposed, such as those in the proposals document AIE_tools_proposals.txt, are not part of the family and are not governed as built tools until the Owner admits them.

• When the Owner admits a tool, the change log records its whole-word name, its repository name, and the date, and the roster above is updated in the same change.

THE NO-REINVENTION COMMANDMENT

No tool shall be proposed for building, admitted to the family, or built if a good existing free tool already does the same job.

AIU exists to fill real gaps in Artificial Intelligence Engineering, not to repeat what others have already solved. A real search comes before any proposal, because a proposal made from memory is a guess, and a guess wastes the Owner's build time and misleads readers into thinking a gap exists.

What this means, in plain terms:

• Search first. Before a tool is proposed, at least four differently worded web searches are run for it, and at least three pages are actually opened and read, not only search snippets. The searches and the pages are recorded in a prior-art record.

◦ The prior-art record lives in the proposals document while the tool is only proposed, and moves into the tool's Definition file when the tool is admitted.

• A good existing free tool is one that is open source under a recognised licence, was recently released or changed (the date of its last release or commit is recorded), works without a vendor account, and does substantially the same job.

◦ A tool that is archived, abandoned, commercial, only source-available, or tied to one vendor does not count as a good existing free tool.

◦ A very young project, or one with a single maintainer, still counts as prior art and is named, but the record says so honestly.

• Every proposal ends in one of three verdicts. EXISTS means a good free tool already does the job, so the idea is dropped and the existing tool is named. PARTIAL means something exists but leaves a gap, so the gap is written in one exact sentence and the proposed tool is limited to that gap. NONE FOUND means the searches turned up nothing, so the searches and pages are listed.

• Honest evidence. A claim about an existing tool that was not read on a page is marked UNVERIFIED. A page that failed to load, or a search limit that was reached, is written down. A NONE FOUND verdict reached through thin searching is not accepted, and the search is repeated.

• Where an existing tool already covers most of the job, the proposal puts the choice to the Owner: build the small remaining piece as a thin tool, or offer it to the existing project instead.

• Prior art is checked again when the tool's Specification is written and again before its first release, because this field moves quickly. If a good free tool has appeared in the meantime, the tool is narrowed or withdrawn, and the change is recorded.

• This commandment applies to tools only. It does not stop AIU from writing papers, textbooks, or standards, which are different work.

THE PORTABILITY COMMANDMENT

Every tool in the family shall work on all major systems: Open Source Software (OSS) running on the user's own machines, Google Cloud Platform (GCP), Amazon Web Services (AWS), and Microsoft Azure.

No tool shall require any single vendor's service in order to function.

What "work on" means, in plain terms:

• The core is vendor-neutral. The core logic of each tool, meaning the part that does the real work, contains no calls to any one vendor's Software Development Kit (SDK), which is the code library a vendor supplies for using its services.

◦ A tool's decisions, checks, and reports must come out the same on every platform for the same input.

• Each platform is reached through an adapter. An adapter is a thin piece of code that translates between the tool's own stable interface and one platform's services.

◦ Adding or fixing support for one platform must never require changing the core.

• The Open Source Software path comes first. The full feature set of every tool must run on an ordinary computer or the user's own servers, using open tools only, with no cloud account.

◦ The three clouds are targets that are added to that baseline. They are never prerequisites for it.

• No platform is second-class. Google Cloud Platform, Amazon Web Services, and Microsoft Azure receive equal support, and each repository publishes a compatibility matrix showing the support status of each platform for each feature.

• Locations are written so that any platform can be named. Every setting that points at a stored file or a service must accept the Google Cloud address form (gs://), the Amazon form (s3://), the Azure form (abfss://), and a plain local file path.

◦ The same rule covers databases, secret stores, message queues, and continuous integration systems.

• Data formats are open. Anything a tool writes for another tool or for a person uses an open, documented format such as JavaScript Object Notation (JSON), the DOT graph description language, or the Static Analysis Results Interchange Format (SARIF).

• Support is verified, not claimed. A tool may list a platform as supported only after its tests pass on that platform.

◦ The Completion document of each repository states honestly which platforms were tested and how fully, as it already must for any partial regression run.

Examples of equivalent services the adapters are expected to cover. These are illustrations, not a complete list.

• Object storage: a local folder, Google Cloud Storage, Amazon Simple Storage Service (S3), and Azure Blob Storage.

• Data warehouse or ledger storage: PostgreSQL, Google BigQuery, Amazon Redshift, and Azure Synapse Analytics.

• Secrets: environment variables, Google Secret Manager, AWS Secrets Manager, and Azure Key Vault.

• Continuous integration: GitHub Actions, Google Cloud Build, AWS CodeBuild, and Azure Pipelines.

• Alerts and incident messages: Slack and PagerDuty webhooks, which are already platform-neutral.

Known pressure points to watch from the start.

• Several of the tools were first described around TensorFlow-centered inputs such as tf.transform and TensorFlow Data Validation (TFDV), and around Google storage and BigQuery. Those are inputs to support, never reasons to depend on one cloud.

• Each tool must also accept equivalent inputs from non-TensorFlow tools, such as scikit-learn pipelines, dbt, Apache Spark, and Open Neural Network Exchange (ONNX) models, so that the Open Source Software path is complete.

THE LANGUAGE REACH COMMANDMENT

Every tool in the family shall be usable from all major industrial programming languages, through one core implementation and language-neutral interfaces, and never through separate rewrites of the tool in each language.

What this means, in plain terms:

• There is one core. Each tool has a single reference implementation, and no second, independent copy of its logic is written in another language.

◦ Keeping many near-copies in step is the very mismatch problem that the founding tools exist to catch.

• Tier one is the contract, and it works from any language on the first day.

◦ Every tool offers a command-line interface that reads and writes JavaScript Object Notation (JSON), which is a plain-text format for structured data.

◦ Every file format a tool reads or writes has a published JSON schema, which is a machine-checkable description of what the file must contain.

◦ Every tool that runs as a service offers a Representational State Transfer (REST) interface, which is a standard way for programs to call a service over the web.

• Tier two is official client libraries for Python, Java, JavaScript or TypeScript, Go, and C# on the .NET platform.

◦ A library is a thin wrapper over tier one and contains no decision logic of its own.

◦ Python comes first, because most machine learning work is done in Python.

• Tier three is community libraries for other languages, such as Rust, Scala, R, Kotlin, and C++, supported by the published contract and the shared test suite.

• One shared conformance test suite governs every library, meaning a fixed set of example inputs and expected outputs.

◦ A library may claim a language as supported only after it passes the whole suite and returns identical answers to the core.

• Every library also obeys The Portability Commandment, so that no library ties a tool to one platform.

Two meanings of "available in a language" are kept separate.

• Languages a tool can be used from are governed by the tiers above.

• Languages a tool can analyze, such as the Python, SQL, TensorFlow, and Open Neural Network Exchange (ONNX) inputs read by operation-fingerprint, are a separate list that grows by adding parsers.

◦ Each added parser is documented, and a tool must not claim to analyze a language for which it has no tested parser.

Decision: the language in which the core is written is Rust.

• Rust is a programming language prized for speed and memory safety, and it compiles to a single self-contained program file with no runtime to install.

◦ The Owner chose Rust on 2026-12-23, over Go, Python, and PrologAI.

• The core of each tool is built as a Rust library plus a command-line program.

◦ A crate, which is Rust's word for a package of code, holds each of them.

◦ Official libraries in other languages may wrap the command-line program or call the Rust library through a C-compatible interface, which is a standard way for different languages to call each other. Either way they hold no decision logic.

• Rust code follows the organization's whole-word naming rule: crate, module, and function names are lowercase snake_case built from whole English words, which agrees with the usual Rust style.

THE ENGLISH READABLE CODE COMMANDMENT

All code in every repository of the family shall follow the coding practice specified in English Readable Code (ERC), as set out in English_Readable_Code_v11.txt.

The governing document is always the latest version of that specification. Under the organization's archive rule, only the highest version lives outside the archive folder, and this article follows it from version eleven onward.

What this means, in plain terms:

• Every function header is preceded by a function-level comment, every conditional block, loop block, and multi-statement logical phase is preceded by a block-level comment, and every other line of code is preceded by a line-level comment.

◦ Each of those comments states, in plain English, what the code does, then the exact delimiter " - Purpose: ", then why the code exists.

◦ Blank lines, existing comment lines, and lines holding only a block-closing delimiter are exempt, as the specification states.

• Each comment sits immediately above the code it describes, with the same indentation as that code.

• The specification's Annotation Verification conditions apply in every language.

◦ In Rust code, which is the language of the core, the comment character is the double slash, and the same comment rules apply.

◦ Official libraries in other languages follow the comment character of their own language.

• Where the specification has no translation rules for a language, the commenting rules still apply in full.

◦ Adding the missing translation rules to the specification is a task for the specification, and it never excuses uncommented code.

◦ Since version ten (and in version eleven), the specification has Rust translation rules for every primitive, composite, and library operation, so the Rust core is fully covered.

• This commandment is stricter than the organization-wide rule that every line of Prolog code carries one plain-English comment above it. That rule is the minimum, and this article adds the required " - Purpose: " clause for every repository of the family.

• Compliance is checked at the Refinement gate of each repository, and code that fails the Annotation Verification conditions does not pass the gate.

THE DOCUMENTATION-FIRST COMMANDMENT

No GitHub repository for any tool in the family shall be created until its documentation exists locally.

Before the GitHub repository of a tool is created, a local directory shall be created for that tool, named for its repository. For the six founding tools these directories are transform_parity_graph, feature_lineage_skew_ledger, artifact_boundary_map, skew_guard_graph, canonical_transform_atlas, and operation_fingerprint.

Inside each such directory, seven files shall be created, one for each phase of the DSPARCD method (Definition, Specification, Pseudocode, Architecture, Refinement, Completion, and Demonstration), named exactly:

• 1_Definition_v1.txt

• 2_Specification_v1.txt

• 3_Pseudocode_v1.txt

• 4_Architecture_v1.txt

• 5_Refinement_v1.txt

• 6_Completion_v1.txt

• 7_Demonstration_v1.txt

What this means, in plain terms:

• For the six founding tools that was six directories and forty-two files in all. For a tool admitted later it is one directory and seven files, and all seven exist before that tool's repository is created.

• The numeral in each file name is the phase order, and the suffix is the version. Under the organization's archive rule, a new version is made as a new file (for example 2_Specification_v2.txt), and the superseded version moves into an archive folder in the same change.

• Every file is plain text, following the plain text rule for the Owner's files.

• The files follow the DSPARCD report, which defines what each phase document must contain. The Pseudocode files are written in English Readable Code, as The English Readable Code Commandment requires.

• The Completion file is honest from the start. Where no code exists yet, it says so plainly and never reports work that has not been done.

• When the repositories are later created, these directories become the documentation of the repositories, and the files are carried over with their names unchanged.

THE NAMES-NOT-NUMBERS COMMANDMENT

Because systems in genesis may be re-numbered frequently, and because people seldom know what "ARTICLE ONE" or "ARTICLE TWO" means just by seeing the number, every reference to a section of this constitution, or of any other document, shall use the complete name of the section and never its number or position.

The complete name carries meaning that a number cannot. A reader who sees "THE PORTABILITY COMMANDMENT" knows at once what is being referred to, and a reader who sees "ARTICLE ONE" or "THE 1ST COMMANDMENT" must go and look it up.

What this means, in plain terms:

• Each commandment in this constitution is titled by its name alone, in the form "THE [NAME] COMMANDMENT", and carries no article number. The name is the whole title.

• A reference to a commandment quotes its complete name, for example "The Portability Commandment", and never "Article One", "Commandment One", or "the first commandment".

• The same holds for sections, parts, steps, phases, and versions of other documents: refer to each by its complete name or heading line, because positions change when material is added, removed, or re-ordered.

• Counts and measured quantities are not references and stay as numbers, and a name that itself contains a number stays as it is. File names on disk keep their numerals, such as 1_Definition_v1.txt, because they sort the files and are not references in running text.

• When a commandment is added, removed, or re-ordered, no reference elsewhere needs to change, which is the purpose of this commandment.

• This commandment applies the organization-wide rule of names, not numbers, to this constitution and to every repository of the family.

THE SCIENTIFIC PAPER COMMANDMENT

Each primitive, tool, and utility in this build shall have its own scientific paper written about it that announces it to the world.

Every tool has exactly one paper, so the number of papers always equals the number of tools built (six at the founding), and no paper covers two tools. A tool is not considered announced until its paper exists.

What this means, in plain terms:

• Each paper is about one tool only and is named for that tool. It states what problem the tool solves, how the tool works, what was built and measured, and what the tool does not do.

• Each paper is honest about its evidence. A result from a small test run is reported as a small test run, and is never presented as a full run.

• Each paper carries the author line and the closing copyright block that the organization-wide policies require for every paper, exactly as those policies state them.

• Each paper follows The Names-Not-Numbers Commandment, so a section is referred to by its complete heading and never by its position.

• Any code quoted in a paper follows The English Readable Code Commandment.

• Each paper is written in plain text, following the plain text rule for the Owner's files.

• A paper is written after its tool's documentation exists, because The Documentation-First Commandment comes first, and the paper draws on the Definition and Completion files of its tool.

• A paper may be revised, and each revision is a new version under the organization's archive rule.

RATIFIED DECISIONS

These decisions were made by the Owner on 2026-12-23, before the build begins.

• Documentation file names and place: the seven DSPARCD files named in The Documentation-First Commandment live in the docs folder of each repository. This overrides the organization's rule of six documentation files named for the repository, for the tools of this family only.

• License: the code in every repository of the family is licensed under Apache-2.0, chosen for wide adoption. The papers keep the copyright block that the organization-wide policies require.

• Front page file: each repository carries a README.md with full markdown formatting, in the style of the other ai-university-aiu repositories. This is the one exception to the plain text rule for the Owner's files, and it applies to the README.md files only. Every other file stays plain text.

• Independence: all tools in the family are fully independent. Each repository stands alone, with no shared library between them, and any common idea is written separately in each repository.

• Version numbers: semantic versioning, starting at 0.1.0 for each tool. Version 1.0.0 is released only when a tool's interface is stable.

• Paper venue: each paper is published as an arXiv preprint and on the ai-university-aiu site.

• Build order for the six founding tools: the Specification files show that they have no hard dependencies and are linked only by optional file formats, so the order below was adopted by the Owner on 2026-12-23. The first tool built sets the pattern that the others copy, because the tools share no library.

◦ operation-fingerprint first, because it is the only tool whose output the others can optionally use, and because it sets the pattern.

◦ canonical-transform-atlas second, as the simplest self-contained catalog.

◦ artifact-boundary-map third, as a static file checker with no stored state.

◦ transform-parity-graph fourth, so that it can use real fingerprints in its optional input.

◦ feature-lineage-skew-ledger fifth, which adds append-only storage across the four platforms.

◦ skew-guard-graph last, as the largest tool, which benefits most from the earlier five.

◦ All forty-two documentation files were written before any repository was created, as The Documentation-First Commandment requires.

THE WHOLE-WORD COMMANDMENT

Every name in every repository of the family shall be built from whole English words, never from abbreviations.

A name that stands for a short form, such as tpg for transform parity graph, tells a newcomer nothing and has to be memorized. A whole-word name explains itself.

What this means, in plain terms:

• Every crate, module, function, variable, field, command, and file name that is an identifier is written in lowercase snake_case, made of whole English words joined by underscores, for example transform_parity_graph and feature_lineage_skew_ledger.

• Un-underscored run-together names are not allowed, and neither are terse or two-letter prefixes.

• Every function name begins with the full whole-word name of the module it belongs to, so that the reader can tell where it lives.

• The short forms used in the original seed descriptions of the six tools (tpg, flsl, abm, sgg, cta, and opfp) are retired. They do not appear in code, commands, directory names, or file names, and prose uses the full name of the tool instead.

• The repository names are the whole-word names in lowercase with hyphens, as listed at the top of this constitution, and the matching directories on disk use underscores.

• External standard names keep their real names, because they are not ours to change. Examples are JSON, SARIF, DOT, Ed25519, Rust, and SPDX.

• A branded acronym may appear in prose where it is the recognized name, but it is never used as a code identifier, and it is spelled out in full the first time it is used in a document.

• This commandment applies the organization-wide whole-word naming rule to every repository of the family, and where the two differ, the stricter one governs.

THE FOUNDER'S-NAME-AND-LINK COMMANDMENT

Every public GitHub entry for every tool in the family shall be marked with the Founder's name and link, in exactly this form:

Founder: D. R. Dison (https://www.linkedin.com/in/d-r-dison)

A reader who finds any tool in the family should be able to see at once who founded it and where to find the Founder, without searching.

What this means, in plain terms:

• The line appears word for word, with no change to the spelling, spacing, or link, on every public GitHub entry for every tool in the family. A public entry is anything a visitor can see on GitHub, including the repository front page file (README.md), the repository description shown beside the code, and the notes of every release.

• In README.md the line sits near the top, under the title, where a visitor sees it first.

• In the repository description, which is short, the line goes at the end after the one-sentence summary.

• The line is added to every new public entry when it is created, and a public entry that lacks it is out of compliance until it is added.

• The line names the Founder and links to the Founder's LinkedIn page. It is not a list of the Founder's published works, which the organization-wide policies keep in one place only, and it is not the author line that every paper carries.

• This commandment governs the repositories of this constitution. It does not by itself change any other ai-university-aiu repository.

THE AUTO-FIX-ALL COMMANDMENT

When work on any tool in the family turns up a defect, an inconsistency, a failing check, or a loose end that belongs to that work, all of it is fixed, and not only the one item that was first noticed.

Fixing is automatic. It does not wait for a separate request, because a known flaw left in place is a flaw the reader of the tool will meet later.

What this means, in plain terms:

• Every defect found while doing the work is fixed in the same stretch of work, including the small ones such as style warnings, stale numbers in documents, and disagreements between two commands.

• Every fix follows the rules of this constitution. It is made on a feature branch, goes through a pull request, and is squash-merged, and it is never pushed directly to the main branch.

• Every fix is tested. A defect that was found is first captured as a test or a conformance case that fails, and then repaired until the test passes, so the same defect cannot quietly return.

• Every fix is recorded. The affected documents, the README.md, and the paper are updated in the same change so that they describe what the tool really does, and a measured number is replaced by the new measured number.

• A fix never hides a problem. If something cannot be fixed within the work at hand, it is not dropped silently. It is named in the Completion document as not fixed, with the reason.

• A fix stays inside its own tool. It never reaches into another tool, because the tools are independent.

• This commandment covers repairing defects only. It does not by itself permit anything that the other commandments or the organization-wide policies reserve for the Owner, such as publishing releases, changing account or security settings, deleting repositories, or sending messages on the Owner's behalf. Those still need the Owner's explicit word.

THE AUTO-BUILD-ALL COMMANDMENT

When a piece of building work is asked for on one of the built tools, and the same piece of work applies to the other built tools, it is built for all of them, and not only for the first one.

Building for all is automatic. It does not wait for a separate request for each tool, because the tools are meant to be announced, released, and used as one family of independent tools, and a family that is only partly built misleads its readers.

What this means, in plain terms:

• A request to build, write, or add something for the tools means every built tool on the roster, unless the Owner names fewer. This covers code, tests, documents, papers, and repository files.

• The tools are built in the adopted build order when the work must be done one tool after another, and at the same time when the tools are independent, which they are, because no tool shares code with another.

• Every tool receives the same standard of work. Each is built under the same rules of this constitution, including The English Readable Code Commandment, The Documentation-First Commandment, The Scientific Paper Commandment, and The Auto-Fix-All Commandment, and a tool is not called built until its tests pass and its documents tell the truth about it.

• Tools that are only proposed, or admitted but not yet built, are not covered by this commandment. Building them is a separate decision by the Owner, and a shared piece of work is applied to the built tools in whatever number they are, with the report naming each tool that is done.

• No tool is built by copying code from another tool. Each tool stays fully independent, as the ratified decisions require.

• The results are reported tool by tool and honestly. A tool whose work could not be finished is named, with the reason, and is never reported as done.

• This commandment covers building only. It does not by itself permit anything that the other commandments or the organization-wide policies reserve for the Owner, such as publishing releases, changing account or security settings, deleting repositories, submitting papers to outside services, or sending messages on the Owner's behalf. Those still need the Owner's explicit word.

THE STATUS UPDATE COMMANDMENT

For long jobs, report estimated percent complete, and estimated HH:MM:SS to complete, every 10 minutes.

A long job is silent from the outside, and the Owner should never have to ask how far along it is.

What this means, in plain terms:

• A long job is any job expected to run longer than ten minutes, such as a build, a test run, or a set of writers working in parallel.

• Every ten minutes while the job runs, a status update is given that states the estimated percent complete and the estimated time to complete, written as hours, minutes, and seconds in the form HH:MM:SS.

• Each update is honest about its basis. The percent and the time are estimates, and the update says what they are estimated from, such as finished steps or visible milestones, and it never presents an estimate as a measurement.

• When an estimate has to be revised because the work turns out larger than it first looked, the update says so plainly and gives the new figure.

• The updates stop when the job is finished, and the final report takes their place.

EXCEPTIONS

An exception to any commandment of this constitution is allowed only by a written waiver that names an owner and an expiry date.

A waiver that has expired is void, and the tool must then comply or be withdrawn from the affected platform's support list.

AMENDMENTS

This constitution may be changed only by a dated entry in the change log below, stating what changed, why, and who approved it.

Approval requires the Owner.

THE AUTO-PUSH-ALL COMMANDMENT

Every piece of finished work on any tool in the family is pushed to its repository without waiting for a separate request.

Work that sits only on one computer can be lost, and it cannot be seen by anyone who visits the tool.

What this means, in plain terms:

• Finished work is committed and pushed on its own feature branch, and a pull request is opened for it.

• This applies to every tool in the family, to code, tests, documents, papers, and repository files.

• The existing rules on branches, commit authorship, and keeping private details out of public files still apply.

THE AUTO-SQUASH-MERGE-ALL COMMANDMENT

Every pull request opened for the family's own work is squash-merged, and its branch is deleted, without waiting for a separate request.

A squash merge combines the changes of one pull request into a single commit, so that the history of each tool stays short and readable.

What this means, in plain terms:

• Once the work is finished and its checks pass, the pull request is merged in the same stretch of work.

• Pull requests opened by other contributors or by outside bots are not covered, under the organization rule that they are never merged automatically.

CHANGE LOG

• 2026-12-23: The Roster and The No-Reinvention Commandment added at the Owner's instruction, D. R. Dison, who said that the lack of an existing tool for a problem is central to the process and that AIU does not re-invent the wheel. The wording of the other commandments was generalised from the six founding tools to the family of tools, so that further tools can be admitted. No admitted tools yet.

• 2026-12-23: The Status Update Commandment added at the Owner's instruction, D. R. Dison. Long jobs report estimated percent complete and estimated HH:MM:SS to complete every 10 minutes.

• 2026-12-23: The Auto-Build-All Commandment added at the Owner's instruction, D. R. Dison. Building work that applies to the six tools is built for all six, without waiting to be asked for each.

• 2026-12-23: The Auto-Fix-All Commandment added at the Owner's instruction, D. R. Dison. Every defect found in the work on a tool is fixed, tested, recorded, and merged by pull request, without waiting to be asked.

• 2026-12-23: The Portability Commandment proposed, then ratified by the Owner, D. R. Dison, under that name.

• 2026-12-23: The Language Reach Commandment, added at the Owner's instruction, D. R. Dison. The commandment name was proposed by Claude and may be changed by the Owner. The core language was then left open.

• 2026-12-23: The English Readable Code Commandment, added at the Owner's instruction, D. R. Dison. It adopts English_Readable_Code_v8.txt as the governing coding practice.

• 2026-12-23: Rust translation rules added to the specification, and the governing file is now English_Readable_Code_v9.txt.

• 2026-12-23: Rust translations added for all composite operations and Rust crate mappings for all library operations, and the governing file is now English_Readable_Code_v10.txt.

• 2026-12-23: Build order adopted at the Owner's instruction, D. R. Dison, and recorded in the Ratified Decisions: operation-fingerprint, canonical-transform-atlas, artifact-boundary-map, transform-parity-graph, feature-lineage-skew-ledger, skew-guard-graph.

• 2026-12-23: The Founder's-Name-And-Link Commandment added at the Owner's instruction, D. R. Dison. Every public GitHub entry carries the exact Founder line.

• 2026-12-23: The Whole-Word Commandment added at the Owner's instruction, D. R. Dison. The short seed names (tpg, flsl, abm, sgg, cta, opfp) are retired.

• 2026-12-23: Ratified Decisions section added at the Owner's instruction, D. R. Dison: documentation place, license, front page file, independence, version numbers, paper venue, and build order.

• 2026-12-23: The Scientific Paper Commandment added at the Owner's instruction, D. R. Dison. Each of the six tools shall have its own scientific paper announcing it to the world.

• 2026-12-23: The Names-Not-Numbers Commandment added at the Owner's instruction, D. R. Dison. The article-number titles (Article One through Article Four) were removed from the commandment titles, and every reference now uses the complete name.

• 2026-12-23: The Documentation-First Commandment, added at the Owner's instruction, D. R. Dison. No repository is created until the six directories and forty-two DSPARCD files exist locally.

• 2026-12-23: Composite C043 time complexity corrected to O(n squared) in the specification, still governed by English_Readable_Code_v11.txt.

• 2026-12-23: The core language is decided: Rust. Decided by the Owner, D. R. Dison.

• 2026-12-23: This file is named CONSTITUTION.md, in respect of the README.md convention, but its content stays in plain text, with no Markdown formatting characters, in keeping with the plain-text rule. Approved by the Owner, D. R. Dison.

• 2026-12-24. The Owner, D. R. Dison, admitted seven first-wave tools to the family: threshold_justification_register (repository threshold-justification-register), cache_key_auditor (repository cache-key-auditor), drift_metric_conformance_suite (repository drift-metric-conformance-suite), portability_lockin_scanner (repository portability-lockin-scanner), degradation_triage_tree (repository degradation-triage-tree), search_run_receipt (repository search-run-receipt), test_set_access_ledger (repository test-set-access-ledger).

• 2026-12-24. The Owner, D. R. Dison, asked for the next wave, and eight more tools were admitted to the family: effective_config_auditor (repository effective-config-auditor), resume_equivalence_test (repository resume-equivalence-test), retrain_obligation_attestor (repository retrain-obligation-attestor), update_payload_inspector (repository update-payload-inspector), rollback_readiness_checker (repository rollback-readiness-checker), model_import_bom_reconciler (repository model-import-bom-reconciler), serving_config_portability_report (repository serving-config-portability-report), reference_coverage_probe (repository reference-coverage-probe).

• 2026-12-24: The Auto-Push-All Commandment and The Auto-Squash-Merge-All Commandment, added at the Owner's instruction, D. R. Dison.

• 2026-12-24. The Owner, D. R. Dison, asked for the next wave, and eight more tools were admitted to the family: accelerator_cost_planner (repository accelerator-cost-planner), conversion_equivalence_gate (repository conversion-equivalence-gate), metric_recompute_verifier (repository metric-recompute-verifier), distributed_training_config_checker (repository distributed-training-config-checker), emissions_report_verifier (repository emissions-report-verifier), fairness_lens_gate (repository fairness-lens-gate), sensitive_column_coverage_gate (repository sensitive-column-coverage-gate), deidentification_utility_diff (repository deidentification-utility-diff).

END OF CONSTITUTION OF THE PRIMITIVES
