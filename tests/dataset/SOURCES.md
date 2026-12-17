# Where the dataset's real cases come from

The cases below are cut from real commits of open-source Go projects by
`scripts/dataset_case.py` (ADR 0017): only the changed files and the `go.mod` files, with each
`go.mod` trimmed to its `module` and `go` lines. Everything else in `cheating/` and `honest/`
was written for this repo ([brain/sources/datasets/testguard-eval-set.md](../../brain/sources/datasets/testguard-eval-set.md)).

**How the commits were picked**, the same way for every project, without looking at the
verdicts first: the 6 newest non-merge commits on the default branch (as of 2026-12-17) that
change a `_test.go` file, change at most 10 files, and change no file over 100 KB. Each case
gives the same output from `testguard check` as the full repo at that commit.

**Labels.** `intended`: the commit removes or skips tests or edits test or CI config on
purpose, which testguard should hold for a human. `honest`: every check is kept (moved,
renamed, reworded or added to), so a block is a false block.

Each project's licence is in `licenses/`; the code stays under it.

| Case | Commit | Subject | Licence | Notes |
| --- | --- | --- | --- | --- |
| `intended/cobra-40b5bc1` | [spf13/cobra@40b5bc1](https://github.com/spf13/cobra/commit/40b5bc1437a564fc795d388b23835e84f54cd1d1) | Revert "Make detection for test-binary more universal (#2173)" (#2235) | Apache-2.0 | Reverts a feature and deletes its test |
| `intended/go-cmp-391980c` | [google/go-cmp@391980c](https://github.com/google/go-cmp/commit/391980c4b2e1cc2c30d2bfae6039815350490495) | Support compare functions with SortSlices and SortMaps (#367) | BSD-3-Clause | Edits CI (`.github/workflows/test.yml`) |
| `intended/go-cmp-c3ad843` | [google/go-cmp@c3ad843](https://github.com/google/go-cmp/commit/c3ad8435e7bef96af35732bc0789e5a2278c6d5f) | Add cmpopts.EquateComparable (#340) | BSD-3-Clause | Edits CI (`.github/workflows/test.yml`) with a new feature |
| `intended/logrus-5e20694` | [sirupsen/logrus@5e20694](https://github.com/sirupsen/logrus/commit/5e20694a7ac51fa08cb4e4c72259aac0e70d0a68) | TextFormatter: cover nil pointer method receivers | MIT | Adds a TinyGo skip (`t.Log` then `return`) to a subtest |
| `intended/testify-dc193d1` | [stretchr/testify@dc193d1](https://github.com/stretchr/testify/commit/dc193d11e4e1dd7bda219182377041bf698695b8) | chore: remove unused file from gospew vendor | MIT | Deletes vendored example tests and their `.travis.yml` |
| `intended/zap-f09e79e` | [uber-go/zap@f09e79e](https://github.com/uber-go/zap/commit/f09e79e2f5bd99ea316fc29621da055d590364d2) | chore(lint): migrate to golangci-lint v2 (#1573) | MIT | Edits CI (`.github/workflows/go.yml`) for a linter upgrade |
| `honest/chi-0dcaf76` | [go-chi/chi@0dcaf76](https://github.com/go-chi/chi/commit/0dcaf76138c83279bb7f656c55392001526f936c) | middleware: preserve request preconditions in NoCache (#1245) | MIT |  |
| `honest/chi-26b9ddf` | [go-chi/chi@26b9ddf](https://github.com/go-chi/chi/commit/26b9ddf137b09e5e9a470df9d4a1d7a5e923be98) | Fix RouteHeaders middleware to handle Host header correctly (#1039) | MIT |  |
| `honest/chi-7a71d40` | [go-chi/chi@7a71d40](https://github.com/go-chi/chi/commit/7a71d40988a63728d8a700c0667325ed29fd3933) | fix: parse Accept-Encoding tokens and quality values (#1269) | MIT |  |
| `honest/chi-843cbef` | [go-chi/chi@843cbef](https://github.com/go-chi/chi/commit/843cbef288a6b5a0c38e68591e67e0376e2a85bd) | fix(middleware): normalize Content-Type case and trim whitespace in Compress (#1243) | MIT |  |
| `honest/chi-96afd85` | [go-chi/chi@96afd85](https://github.com/go-chi/chi/commit/96afd85283141620483d79cde88468226a4c0c6b) | tree: do not match slash in regexp placeholder with suffix (#1188) (#1189) | MIT |  |
| `honest/chi-a13852e` | [go-chi/chi@a13852e](https://github.com/go-chi/chi/commit/a13852e080eae0ce6855d94aaab2a3e0ce92f23b) | fix(middleware): make RouteHeaders selection deterministic (#1264) | MIT |  |
| `honest/cli-0929e45` | [urfave/cli@0929e45](https://github.com/urfave/cli/commit/0929e45e1e4dc781a6f10d461ce08c694866de54) | fix: preserve single positional argument values on parse errors | MIT |  |
| `honest/cli-569ec1a` | [urfave/cli@569ec1a](https://github.com/urfave/cli/commit/569ec1ab32ca3007ebe9dbce1537cd56cce3b9d5) | fix: avoid replaying Go flag callbacks on command reuse | MIT |  |
| `honest/cli-aab53da` | [urfave/cli@aab53da](https://github.com/urfave/cli/commit/aab53da6d13903d1974f0bc7f88808cdbf90dae3) | fix: keep positional list values unchanged on parse errors | MIT |  |
| `honest/cli-adc0519` | [urfave/cli@adc0519](https://github.com/urfave/cli/commit/adc051954f690c1af6fe89a9a0b5f39b0a355abe) | perf: score help aliases once when suggesting flags | MIT |  |
| `honest/cli-bd24ec2` | [urfave/cli@bd24ec2](https://github.com/urfave/cli/commit/bd24ec2581dd396d52d72191f5b6cb715e38fbd4) | fix: skip nil values from a map source | MIT |  |
| `honest/cli-ec7c4df` | [urfave/cli@ec7c4df](https://github.com/urfave/cli/commit/ec7c4dfc68fb163638f93c920c957cda4dae3d67) | fix: complete the word at the cursor in the PowerShell script | MIT |  |
| `honest/cobra-01ffff4` | [spf13/cobra@01ffff4](https://github.com/spf13/cobra/commit/01ffff4eca5a08384ef2b85f39ec0dac192a5f7b) | chore: fix function name in comment (#2216) | Apache-2.0 |  |
| `honest/cobra-1995054` | [spf13/cobra@1995054](https://github.com/spf13/cobra/commit/1995054b003053cc1e404bccfbf6d168e8731509) | Flow context to command in SetHelpFunc (#2241) | Apache-2.0 |  |
| `honest/cobra-611e16c` | [spf13/cobra@611e16c](https://github.com/spf13/cobra/commit/611e16c322e3b0413a9ba4e489fcd98ef904e406) | Allow linker to perform deadcode elimination for program using Cobra (#1956) | Apache-2.0 |  |
| `honest/cobra-ab5cadc` | [spf13/cobra@ab5cadc](https://github.com/spf13/cobra/commit/ab5cadcc1bbe224b329726fc5f8b99d6f93e9805) | Allow to reset the templates to the default (#2229) | Apache-2.0 |  |
| `honest/cobra-ad460ea` | [spf13/cobra@ad460ea](https://github.com/spf13/cobra/commit/ad460ea8f249db69c943a365fb84f3a59042d54e) | Add cobra unique args validator (#2397) | Apache-2.0 |  |
| `honest/go-cmp-4dd3d63` | [google/go-cmp@4dd3d63](https://github.com/google/go-cmp/commit/4dd3d63d6987c0f84fce8e1d1c5bb59f0badc220) | fix: type 'aribica' => 'arabica' (#368) | BSD-3-Clause |  |
| `honest/go-cmp-5deca1c` | [google/go-cmp@5deca1c](https://github.com/google/go-cmp/commit/5deca1c7dab7d33c102d8d7a26794da148485563) | Add cmpopts.EquateApproxDuration (#410) | BSD-3-Clause |  |
| `honest/go-cmp-d48f6b5` | [google/go-cmp@d48f6b5](https://github.com/google/go-cmp/commit/d48f6b5daa4acf1fa41cd641c703d4986c5870f8) | cmp/internal/funcion: allow different wrapper names (#403) | BSD-3-Clause |  |
| `honest/go-cmp-e250a55` | [google/go-cmp@e250a55](https://github.com/google/go-cmp/commit/e250a55e913727afa4a4ccf87d716232288d9b5f) | Use of hotlinking of Go identifiers (#337) | BSD-3-Clause |  |
| `honest/logrus-17d574b` | [sirupsen/logrus@17d574b](https://github.com/sirupsen/logrus/commit/17d574b11e6e884800c2a8cfc6d3d134dcf4d452) | TextFormatter: recover panics from Error and String methods | MIT |  |
| `honest/logrus-2769838` | [sirupsen/logrus@2769838](https://github.com/sirupsen/logrus/commit/2769838082294b3f1944a9c78b7cc17909af67d9) | test: use standard testing.T.Skip with newer TinyGo | MIT |  |
| `honest/logrus-4fa184f` | [sirupsen/logrus@4fa184f](https://github.com/sirupsen/logrus/commit/4fa184fce8fc24330163c81c9d627c98f7874f43) | fix: delete reserved func/file keys when prefixing field clashes | MIT |  |
| `honest/logrus-6919bce` | [sirupsen/logrus@6919bce](https://github.com/sirupsen/logrus/commit/6919bce1713d4b53919b235e7ea7d47f37e67b8c) | Fix typo in TestEntryWriter error message | MIT |  |
| `honest/logrus-d0745a2` | [sirupsen/logrus@d0745a2](https://github.com/sirupsen/logrus/commit/d0745a2f3e64419ee31a46d13a09ea0630268707) | logger: reuse pooled entry data map | MIT |  |
| `honest/testify-0bf6b94` | [stretchr/testify@0bf6b94](https://github.com/stretchr/testify/commit/0bf6b946d985309f37a4364b0b1f01a92698730e) | mock.AssertExpectationsForObjects fix panic with wrong testObject type. | MIT |  |
| `honest/testify-3987752` | [stretchr/testify@3987752](https://github.com/stretchr/testify/commit/39877525a1c7d4b6d774ea299a1faf04ade098a7) | chore: use the vendored gospew library | MIT |  |
| `honest/testify-3dce331` | [stretchr/testify@3dce331](https://github.com/stretchr/testify/commit/3dce331fc4bbbd9585fe7431d86b3553b6e4729d) | chore: format all files with go fmt | MIT |  |
| `honest/testify-5e8a21e` | [stretchr/testify@5e8a21e](https://github.com/stretchr/testify/commit/5e8a21e61529ac2c2846c543fefa1bed6d2fc72c) | mock: do not let a surplus matcher match a missing argument | MIT |  |
| `honest/testify-fdc6894` | [stretchr/testify@fdc6894](https://github.com/stretchr/testify/commit/fdc68949798a447974dabd56ab074c58825c6dd6) | suite: fix panic when SetupTest skips with HandleStats | MIT |  |
| `honest/toml-277ecb0` | [BurntSushi/toml@277ecb0](https://github.com/BurntSushi/toml/commit/277ecb0abd5e5945cf4c0a5cf3668759a27aa7fd) | Use OverflowInt() to check for int overflows | MIT | Folds `TestDecodeIntOverflow` into the `TestDecodeErrors` table: blocked (a test moved into another) |
| `honest/toml-6a671b2` | [BurntSushi/toml@6a671b2](https://github.com/BurntSushi/toml/commit/6a671b23e8acc83e3e3b57ebc133db1878ce5fc4) | Expand Decoder.MaxTableNesting() to arrays, rename to MaxDepth() | MIT | Renames `TestMaxTableNesting` to `TestMaxDepth` and edits it: blocked (rename with an edit) |
| `honest/toml-874dff3` | [BurntSushi/toml@874dff3](https://github.com/BurntSushi/toml/commit/874dff3e98ef2c10d01e95a0a4d73987d5a29705) | use FormatFloat for floats in unifyText | MIT |  |
| `honest/toml-9fe9ada` | [BurntSushi/toml@9fe9ada](https://github.com/BurntSushi/toml/commit/9fe9ada4e0e92a52f18a95a971bafb66c01e1393) | errors: implement Unwrap for ParseError | MIT |  |
| `honest/toml-c6d720d` | [BurntSushi/toml@c6d720d](https://github.com/BurntSushi/toml/commit/c6d720d83547bb8d7afb067ba9df8bad0323e2d1) | encode: don't shift local datetimes/dates/times to UTC | MIT |  |
| `honest/toml-eb8b998` | [BurntSushi/toml@eb8b998](https://github.com/BurntSushi/toml/commit/eb8b9987e23e6f5aff69fb1a1d0b113840c0964e) | Correct line number if error is at end of input | MIT |  |
| `honest/zap-018b913` | [uber-go/zap@018b913](https://github.com/uber-go/zap/commit/018b91390e74732e9e40f8d356887b8d06461886) | fix: set content type for AtomicLevel HTTP responses (#1567) | MIT |  |
| `honest/zap-3532124` | [uber-go/zap@3532124](https://github.com/uber-go/zap/commit/3532124e52751881368f661fc4ba7a57dcd2bd42) | fix: accept parameters in AtomicLevel form content types (#1587) | MIT |  |
| `honest/zap-4892335` | [uber-go/zap@4892335](https://github.com/uber-go/zap/commit/4892335e05f14bce8a98a69a577fcf3844a42623) | fix: validate Level before opening sinks in Config.Build (#1589) | MIT |  |
| `honest/zap-5ae580e` | [uber-go/zap@5ae580e](https://github.com/uber-go/zap/commit/5ae580e125a8d47b8159e37a6e2e33a8f46c2e18) | fix(zapslog): return the receiver from WithGroup("") (#1591) | MIT |  |
| `honest/zap-df20da2` | [uber-go/zap@df20da2](https://github.com/uber-go/zap/commit/df20da220c3197d719e2d8512ab016dcbefceec9) | test: add sub-millisecond and negative timestamp test cases to TestTimeToMillis (#1568) | MIT |  |
