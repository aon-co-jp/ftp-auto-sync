> Latest translations / 翻訳の最新版: [0-LATEST-TRANSLATIONS.md](0-LATEST-TRANSLATIONS.md)

# ftp-auto-sync

**EN:** Watch a local folder and sync changes to FTP on Windows — optional anchor mapping, AI confirmation, and many profiles.  
**JA:** Windows 向けにローカルフォルダを監視し、変更を FTP に同期するツールです。アンカー階層の揃え方、AI による確認、多数プロファイルに対応します。

### Short descriptions for Git hosts (GitHub「About」など)

Copy from these one-line files:

- **English:** [`DESCRIPTION.en.txt`](DESCRIPTION.en.txt)
- **日本語:** [`DESCRIPTION.ja.txt`](DESCRIPTION.ja.txt)

---

## English

### Overview

`ftp-auto-sync` is a small Python application with:

- **GUI** (`app.py`) and **CLI** (`ftp_watcher.py`)
- **Debounced** uploads after file changes
- Optional **remote backup** before overwrite: `filename-YYYY-MM-DD-HHmm.ext`
- Optional **anchor sync**: match a folder name (e.g. `auto`) between local tree and FTP, with a configurable search depth on the server
- **Approval cache** for mapping; optional **OpenAI-compatible** Chat Completions to phrase the confirm dialog
- **`max_sync_directory_depth`**: limit how many directory levels are synced (`-1` = no limit)
- Up to **100,000 profiles** in SQLite under `%LOCALAPPDATA%\FTPAutoSync\profiles.db`
- **Ver2** (`v2_git_assist.py`): optional Git assist — after upload or path rename, the app can ask (via AI when configured, or fixed templates) whether to use Git for local file/folder name history and optional GitHub sync. The confirmation text is provided in **English, Japanese, Simplified Chinese, Korean, Russian, German, Arabic, and Persian**. If Git is missing, install instructions use the same eight languages.

### Requirements

- Python 3.10+
- Dependencies: see `requirements.txt`

### Install

```bash
cd ftp-auto-sync
pip install -r requirements.txt
```

### Run

GUI:

```bash
python app.py
```

CLI (expects a JSON config path; for profiles, export or mirror settings into a file if you use CLI only):

```bash
python ftp_watcher.py -c path/to/config.json
```

### Build Windows EXE (optional)

```powershell
.\build.ps1
```

Output: `dist\FTPAutoSync.exe` (PyInstaller is installed by the script if missing).

### Windows installer (Inno Setup)

1. Install [Inno Setup 6](https://jrsoftware.org/isdl.php) on the build machine.
2. From the repo root run:

```powershell
.\build_installer.ps1
```

This builds the EXE then compiles `installer\FTPAutoSync.iss`. Output: `release\FTPAutoSync_Setup_<version>.exe`. See [`installer/README.md`](installer/README.md). Bump `#define MyAppVersion` in `installer/FTPAutoSync.iss` when releasing.

### Configuration

- Use the GUI to create and save **profiles** (FTP host, credentials, local root, sync options).
- `config.example.json` is a **template**; runtime data is stored under `%LOCALAPPDATA%\FTPAutoSync\`.

### Security

Do **not** commit real passwords or API keys. Secrets stay in the local profile database on your PC.

### License

[MIT](LICENSE)

### Contributing

Issues and pull requests are welcome.

---

## 日本語 (Japanese)

### 概要

`ftp-auto-sync` は次の機能を備えた小さな Python アプリです。

- **GUI**（`app.py`）と **CLI**（`ftp_watcher.py`）
- ファイル変更を **デバウンス** してから FTP アップロード
- 上書き前にリモート既存ファイルを **日時付きファイル名へ退避**（任意）
- **アンカー同期**（任意）: ローカルとサーバーで同じフォルダ名（例: `auto`）を基準にパスを揃え、サーバー側の探索深さを設定可能
- マッピングの **承認をキャッシュ**；任意で **OpenAI 互換 API** により確認文を言い換え
- **`max_sync_directory_depth`**: 同期するディレクトリの深さ上限（`-1` で無制限）
- SQLite に **最大 10 万件**のプロファイル（`%LOCALAPPDATA%\FTPAutoSync\profiles.db`）
- **Ver2**（`v2_git_assist.py`）: アップロード後やパス変更時に、Git でファイル／フォルダ名を記録し、必要なら GitHub 連携の準備としてよいかを確認。**英語・日本語・简体中文・韓国語・ロシア語・ドイツ語・アラビア語・ペルシャ語（فارسی）**の 8 言語ブロックで表示（AI 利用時は API が生成、オフライン時は固定文）。Git 未インストール時も同 8 言語でインストール案内。

### Git ホスト用の一行説明（GitHub「About」など）

次のファイルをそのままコピーして使えます。

- **English:** [`DESCRIPTION.en.txt`](DESCRIPTION.en.txt)
- **日本語:** [`DESCRIPTION.ja.txt`](DESCRIPTION.ja.txt)

### 動作環境

- Python 3.10 以上
- 依存パッケージ: `requirements.txt` を参照

### インストール

```bash
cd ftp-auto-sync
pip install -r requirements.txt
```

### 起動方法

GUI:

```bash
python app.py
```

CLI（JSON 設定ファイルのパスを指定。プロファイル機能は GUI 主体のため、CLI のみ利用する場合は設定を JSON に書き出して指定してください）:

```bash
python ftp_watcher.py -c path/to/config.json
```

### Windows EXE のビルド（任意）

```powershell
.\build.ps1
```

成果物: `dist\FTPAutoSync.exe`（ビルドスクリプト内で PyInstaller を導入します）。

### Windows インストーラー（Inno Setup）

1. ビルド用 PC に [Inno Setup 6](https://jrsoftware.org/isdl.php) を入れる。
2. リポジトリルートで:

```powershell
.\build_installer.ps1
```

`release\FTPAutoSync_Setup_<バージョン>.exe` が生成されます。詳細は [`installer/README.md`](installer/README.md)。バージョンは `installer\FTPAutoSync.iss` の `#define MyAppVersion` を変更。

### 設定について

- GUI で **プロファイル**（FTP 接続情報・監視フォルダ・同期オプション）を作成し、「プロファイルに保存」します。
- `config.example.json` は **サンプル** です。実行時のデータは `%LOCALAPPDATA%\FTPAutoSync\` 配下に保存されます。

### セキュリティ

**パスワードや API キーをリポジトリに含めないでください。** 秘密情報はご利用の PC 上のプロファイル用データベースにのみ保存されます。

### ライセンス

[MIT](LICENSE)

### コントリビューション

Issue・Pull Request を歓迎します。

## API 方針: REST 全廃・gRPC / Connect へ (2026-11-04)

### 日本語
- **REST は全廃する。新しい API は REST で作らない。** ブラウザや `curl` から呼ぶ API は **Connect の単純呼び出し**(`POST /<パッケージ>.<Service>/<Method>`、`content-type: application/json`、本文は JSON)、サービス間は **gRPC / gRPC-web**(RPoem の管理API `open_runo.admin.v1.Admin` と同じ流儀)。ストリーミングは、必要になってから。
- **既存の REST は、触るときに順に移す。** 移したら旧 REST の経路は消す。移行が終わるまで残るが、**新規には追加しない**。
- **JSON は RS-JSON に統一**する(読み込みは `from_str_secure` / `parse_secure` でサイズ・深さ・重複キーの上限つき、書き出しは `rust_json::fast`)。ブラウザの WASM に `prost` は入れない(サイズが増えるため)。
- **例外(自分たちの API ではなく、相手の規格が決めているもの)**: ACME、OAuth/OIDC のコールバック、第三者(GitHub など)からの Webhook、ヘルスチェック、静的ファイル配信、OTLP など。これらは規格どおりの HTTP を受ける。
- 参考実装: `RPoem`(`open_runo.admin.v1.Admin`)、`open-easy-web`(`server/src/connect.rs`、`proto/open_easy_web/admin/v1/admin.proto`)。
- ※ このリポジトリのコードが既に方針どおりかどうかは、各リポジトリの現状による。この節は方針の記録であり、コードの変更を意味しない。

### English
- **REST is being abolished. New APIs are not built as REST.** APIs called from browsers or `curl` use **Connect unary calls** (`POST /<package>.<Service>/<Method>`, `content-type: application/json`, JSON body); service-to-service calls use **gRPC / gRPC-web** (the same style as RPoem's admin API `open_runo.admin.v1.Admin`). Streaming only when it is actually needed.
- **Existing REST endpoints are migrated one by one, when they are touched.** The old REST route is removed once migrated. Until migration is finished they remain, but **no new ones are added**.
- **JSON is unified on RS-JSON**: reading with `from_str_secure` / `parse_secure` (size, depth and duplicate-key limits), writing with `rust_json::fast`. `prost` is not put into browser WASM (it would grow the binary).
- **Exceptions (shapes dictated by someone else's standard, not our own API)**: ACME, OAuth/OIDC callbacks, webhooks from third parties (e.g. GitHub), health checks, static file serving, OTLP, and so on. These accept plain HTTP as the standard requires.
- Reference implementations: `RPoem` (`open_runo.admin.v1.Admin`) and `open-easy-web` (`server/src/connect.rs`, `proto/open_easy_web/admin/v1/admin.proto`).
- Note: whether the code in a given repository already follows this policy depends on that repository. This section records the policy; it does not mean the code has been changed.

### Deutsch (KI-Übersetzung, redaktionell überarbeitet; noch nicht von Muttersprachlern geprüft)
- **REST wird vollständig abgeschafft; neue APIs entstehen nicht mehr als REST.** APIs, die aus dem Browser oder per `curl` aufgerufen werden, verwenden **unäre Connect-Aufrufe** (`POST /<Paket>.<Service>/<Methode>`, `content-type: application/json`, JSON-Body). Zwischen Diensten kommen **gRPC bzw. gRPC-web** zum Einsatz, im selben Stil wie die Admin-API von RPoem (`open_runo.admin.v1.Admin`). Streaming wird erst ergänzt, wenn es tatsächlich gebraucht wird.
- **Bestehende REST-Endpunkte werden schrittweise umgestellt, und zwar immer dann, wenn man ohnehin an ihnen arbeitet.** Sobald ein Endpunkt umgestellt ist, wird die alte REST-Route entfernt. Bis zum Abschluss der Migration bleiben die übrigen bestehen, es werden aber **keine neuen mehr hinzugefügt**.
- **JSON wird einheitlich über RS-JSON verarbeitet**: Gelesen wird mit `from_str_secure` bzw. `parse_secure` (mit Obergrenzen für Größe, Verschachtelungstiefe und doppelte Schlüssel), geschrieben mit `rust_json::fast`. `prost` wird nicht in das Browser-WASM aufgenommen, da es die Datei vergrößern würde.
- **Ausnahmen (Schnittstellen, deren Form ein fremder Standard vorgibt und die nicht zu unserer eigenen API gehören)**: ACME, OAuth/OIDC-Callbacks, Webhooks von Drittanbietern (z. B. GitHub), Health-Checks, die Auslieferung statischer Dateien, OTLP und Ähnliches. Diese nehmen, wie vom jeweiligen Standard verlangt, gewöhnliches HTTP entgegen.
- Referenzimplementierungen: `RPoem` (`open_runo.admin.v1.Admin`) und `open-easy-web` (`server/src/connect.rs`, `proto/open_easy_web/admin/v1/admin.proto`).
- Hinweis: Ob der Code eines einzelnen Repositorys diese Richtlinie bereits erfüllt, hängt vom jeweiligen Repository ab. Dieser Abschnitt dokumentiert lediglich die Richtlinie; er besagt nicht, dass der Code schon angepasst wurde.

### Русский (перевод выполнен с помощью ИИ и отредактирован; носителями языка пока не проверен)
- **От REST мы полностью отказываемся; новые API больше не создаются в стиле REST.** API, к которым обращаются из браузера или через `curl`, используют **унарные вызовы Connect** (`POST /<пакет>.<Service>/<Method>`, `content-type: application/json`, тело запроса — JSON). Для взаимодействия между сервисами применяются **gRPC и gRPC-web** — в том же стиле, что и административный API RPoem (`open_runo.admin.v1.Admin`). Потоковая передача данных добавляется лишь тогда, когда в ней действительно возникает необходимость.
- **Существующие REST-эндпоинты переводятся поэтапно — по мере того, как с ними приходится работать.** После перевода старый REST-маршрут удаляется. Пока миграция не завершена, оставшиеся эндпоинты сохраняются, но **новые не добавляются**.
- **Работа с JSON унифицирована на основе RS-JSON**: чтение — через `from_str_secure` или `parse_secure` (с ограничениями на размер, глубину вложенности и повторяющиеся ключи), запись — через `rust_json::fast`. `prost` в браузерный WASM не включается, поскольку это увеличило бы размер файла.
- **Исключения (интерфейсы, форму которых определяет чужой стандарт, а не наш собственный API)**: ACME, обратные вызовы OAuth/OIDC, вебхуки сторонних сервисов (например, GitHub), проверки работоспособности, раздача статических файлов, OTLP и тому подобное. Такие интерфейсы принимают обычный HTTP, как того требует соответствующий стандарт.
- Эталонные реализации: `RPoem` (`open_runo.admin.v1.Admin`) и `open-easy-web` (`server/src/connect.rs`, `proto/open_easy_web/admin/v1/admin.proto`).
- Примечание: соответствует ли код конкретного репозитория этой политике, зависит от самого репозитория. Данный раздел лишь фиксирует политику и не означает, что код уже изменён.

## API 方針の補足: 用語の整理と使い分け (2026-11-04)

### 日本語
**1つに統一するものではなく、別の層の話です。** 「REST の代わり」になるのは Connect・gRPC・GraphQL だけで、WASM は画面を作る技術です。

| 用語 | 何か | REST の代わりか |
|---|---|---|
| REST | URL と HTTP メソッドで操作を表す API の作り方 | 全廃する側 |
| **Connect** | `POST /サービス名/メソッド名` に JSON を送る形式。`curl` でもブラウザの `fetch` でも呼べる | はい(**採用**) |
| **gRPC** | 同じ「サービス/メソッド」の考え方を、バイナリ(protobuf)と HTTP/2 で行う形式。速く、ストリーミングも得意 | はい(**サービス同士に採用**) |
| gRPC-web | gRPC のブラウザ向けの変形版 | はい(必要なら) |
| GraphQL | 欲しい項目を問い合わせる形式 | 一部だけ(**問い合わせ(読み取り)専用**) |
| WASM | Rust をブラウザの中で動かす仕組み | いいえ(画面を作る技術) |

- **ブラウザの画面や `curl` から呼ぶ API は Connect**(POST、JSON を RS-JSON で読み書き)。ブラウザの WASM は素の gRPC を話せず、Connect なら `fetch` のままで、`prost` を足さずに済む(画面のサイズも増えない)。
- **サービス同士の通信(サーバー間、重い処理、ストリーミング)は gRPC。** 多くは Connect で足りるので、ストリーミングが必要になった所だけ gRPC に上げる。
- **GraphQL は、まとめて問い合わせたいときの読み取り専用。** 書き込み(操作)には使わない。
- **WASM は画面を作る技術として、そのまま使う。** 画面から呼ぶ API が Connect になっただけ。
- 外部の規格が形を決めるもの(ACME、OAuth のコールバック、第三者の Webhook、ヘルスチェック、静的ファイル、OTLP)は、規格どおりの HTTP のまま。
- **迷ったら Connect。**

### English
**These are not alternatives to unify; they sit at different layers.** Only Connect, gRPC and GraphQL can replace REST; WASM is a way to build the UI.

| Term | What it is | Replaces REST? |
|---|---|---|
| REST | API style that expresses operations through URLs and HTTP methods | The thing being abolished |
| **Connect** | `POST /Service/Method` with a JSON body; callable from `curl` and from a browser `fetch` | Yes (**adopted**) |
| **gRPC** | The same service/method idea over binary (protobuf) and HTTP/2; fast, good at streaming | Yes (**for service-to-service**) |
| gRPC-web | A browser-friendly variant of gRPC | Yes (if needed) |
| GraphQL | A query language: ask for exactly the fields you want | Partly (**read-only queries**) |
| WASM | Runs Rust inside the browser | No (a UI technology) |

- **APIs called from browser screens or `curl` use Connect** (POST, JSON read and written with RS-JSON). Browser WASM cannot speak plain gRPC; with Connect it stays a `fetch`, and `prost` is not needed (the binary does not grow).
- **Service-to-service calls (server to server, heavy work, streaming) use gRPC.** Connect is enough in most places; move a call to gRPC only where streaming is actually needed.
- **GraphQL is read-only**, for queries that gather several pieces of data. It is not used for writes (operations).
- **WASM stays as the way to build the UI.** The API it calls simply became Connect.
- Interfaces whose shape an outside standard dictates (ACME, OAuth callbacks, third-party webhooks, health checks, static files, OTLP) stay plain HTTP.
- **When in doubt, use Connect.**

### Deutsch (KI-Übersetzung, sprachlich überarbeitet; noch nicht von Muttersprachlern geprüft)
**Es geht nicht darum, eine einzige Technik auszuwählen – die Begriffe liegen auf unterschiedlichen Ebenen.** Als Ersatz für REST kommen nur Connect, gRPC und GraphQL in Frage; WASM dagegen ist eine Technik, mit der die Benutzeroberfläche gebaut wird.

| Begriff | Was ist das? | Ersatz für REST? |
|---|---|---|
| REST | Ein API-Stil, bei dem Operationen über URLs und HTTP-Methoden ausgedrückt werden | wird abgeschafft |
| **Connect** | `POST /Dienst/Methode` mit JSON im Body; aufrufbar mit `curl` ebenso wie mit `fetch` im Browser | ja (**gewählt**) |
| **gRPC** | Dasselbe Prinzip aus Dienst und Methode, aber über binäres protobuf und HTTP/2; schnell und gut für Streaming geeignet | ja (**zwischen Diensten**) |
| gRPC-web | Eine für den Browser angepasste Variante von gRPC | ja (bei Bedarf) |
| GraphQL | Abfragesprache, mit der man genau die benötigten Felder anfordert | teilweise (**nur für lesende Abfragen**) |
| WASM | Führt Rust-Code direkt im Browser aus | nein (Technik für die Oberfläche) |

- **APIs, die von Browseroberflächen oder per `curl` aufgerufen werden, verwenden Connect** (POST; JSON wird mit RS-JSON gelesen und geschrieben). WASM im Browser kann kein reines gRPC sprechen. Mit Connect bleibt es bei einem gewöhnlichen `fetch`, und `prost` ist nicht nötig – die WASM-Datei wird dadurch nicht größer.
- **Für die Kommunikation zwischen Diensten (Server zu Server, rechenintensive Aufgaben, Streaming) wird gRPC eingesetzt.** In den meisten Fällen reicht Connect aus; auf gRPC wird nur dort umgestellt, wo Streaming tatsächlich gebraucht wird.
- **GraphQL dient ausschließlich lesenden Abfragen**, wenn mehrere Informationen gebündelt abgefragt werden sollen. Für Schreibzugriffe (Operationen) wird es nicht verwendet.
- **WASM bleibt die Technik für die Oberfläche.** Geändert hat sich lediglich, dass die aufgerufene API nun auf Connect beruht.
- Schnittstellen, deren Form durch einen externen Standard festgelegt ist (ACME, OAuth-Callbacks, Webhooks von Drittanbietern, Health-Checks, statische Dateien, OTLP), bleiben gewöhnliches HTTP.
- **Im Zweifel: Connect.**

### Русский (перевод выполнен с помощью ИИ и литературно отредактирован; носителями языка пока не проверен)
**Это не варианты, из которых нужно выбрать один, а технологии разных уровней.** Заменить REST могут только Connect, gRPC и GraphQL; WASM же — это способ создания пользовательского интерфейса.

| Термин | Что это | Заменяет REST? |
|---|---|---|
| REST | Стиль построения API, при котором операции выражаются через URL и HTTP-методы | отменяется |
| **Connect** | `POST /Сервис/Метод` с телом в формате JSON; вызывается как из `curl`, так и из браузерного `fetch` | да (**выбран**) |
| **gRPC** | Тот же принцип «сервис — метод», но поверх двоичного формата protobuf и HTTP/2; работает быстро и хорошо подходит для потоковой передачи | да (**для связи между сервисами**) |
| gRPC-web | Адаптированный для браузера вариант gRPC | да (при необходимости) |
| GraphQL | Язык запросов: клиент запрашивает ровно те поля, которые ему нужны | частично (**только запросы на чтение**) |
| WASM | Позволяет выполнять код на Rust прямо в браузере | нет (технология для интерфейса) |

- **API, которые вызываются из браузерных интерфейсов или через `curl`, строятся на Connect** (POST; JSON читается и записывается через RS-JSON). Браузерный WASM не умеет работать с «чистым» gRPC. С Connect достаточно обычного `fetch`, а `prost` не требуется — размер WASM-файла не увеличивается.
- **Для обмена между сервисами (сервер — сервер, ресурсоёмкие задачи, потоковая передача) применяется gRPC.** В большинстве случаев достаточно Connect; на gRPC переходят только там, где потоковая передача действительно необходима.
- **GraphQL используется только для чтения**, когда нужно получить сразу несколько связанных данных. Для записи (операций) он не применяется.
- **WASM по-прежнему остаётся технологией для интерфейса.** Изменилось лишь то, что вызываемый им API теперь построен на Connect.
- Интерфейсы, форма которых задана внешним стандартом (ACME, обратные вызовы OAuth, вебхуки сторонних сервисов, проверки работоспособности, статические файлы, OTLP), остаются обычным HTTP.
- **Если есть сомнения — выбирайте Connect.**

## Versionless API の方針 / Versionless API policy (2026-11-25)
**日本語**: このリポジトリのAPIは **Versionless**(URL・パッケージ名に `v1` 等を付けず、互換性を壊さず足すだけで進化させる)。欄は足すだけ・足す欄は省略可能・知らない欄は無視・名前変更は新名を足して旧を非推奨に(期限は既定で6か月以上、使用0を確認してから削除)・enumは未知の値を許容・安全上の緊急修正は例外。既存の `.v1` は呼び出し側を壊さないよう当面残し、版なしの別名を追加して段階的に畳む。詳細・出典は [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md) 末尾。適用はこれから順に行う。
**English**: This repository's APIs are **Versionless**: no `v1` in URLs or package names; evolve by adding only, without breaking compatibility. Only add fields, new fields are optional, ignore unknown fields, rename by adding the new name and deprecating the old (default deadline 6 months or more, remove only after confirming zero use), tolerate unknown enum values, emergency security fixes are the exception. Existing `.v1` names stay for now so callers do not break; a versionless alias is added and `.v1` is retired in stages. Details and sources: the end of [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md). Rollout is step by step.

## 完成まで作り切る方針 / Finish everything policy (2026-11-27)
**日本語**: 全リポジトリで、**未確認は自動で確認し、未実施は実施し、未了は完成させる**(確認を求めず進める)。使用頻度が低いと判断される機能や、**1から作り直す大規模開発になる内容でも、やめずに最後まで開発・TEST・DEBUGする**(別の方式で済ませない、後回しにしない)。進め方: 調査(英語・日本語の検索とGitHub) → 設計 → 実装 → 実機/実データで確認 → 失敗は原因を直して再試験 → README・CLAUDE・PORTING・POLICY を日英で更新 → push。「できた」と書くのは実測した範囲だけ、確認できなかった所は「未確認」と正直に書く。例外(確認を取る): 元に戻せない削除、秘密の公開、所有者の認証・決済・実機操作が要るもの、利用者のシステム設定の変更。
**English**: In every repository, **verify what is unverified, do what is not yet done, and finish what is unfinished** automatically, without asking. Even features that look rarely used, or work that means **a large rewrite from scratch, are developed, tested and debugged to the end** (no substituting another approach, no postponing). Method: research (English and Japanese search plus GitHub) -> design -> implement -> verify on real devices or data -> fix causes and retest on failure -> update README, CLAUDE, PORTING and POLICY in Japanese and English -> push. Write "done" only for what was measured, and say "unverified" honestly for the rest. Exceptions that still need confirmation: irreversible deletions, publishing secrets, anything needing the owner's authentication, payment or real-device actions, and changes to the user's system settings.

## Rust 版(中核・試験済み) / Rust port (core, tested)
**日本語**: `rust/` に Rust 版の中核を追加。監視・デバウンス・FTP/FTPS(ACCT 含む)・上書き前の退避・新しい時だけ送信・アンカー同期(承認の記録は Python 版と同じ署名)・除外/含める規則。本物の FTP サーバー(libunftp)に対する通し試験2件が成功(2026-12-12)。使い方: `cargo run -- -c config.json [--assume-yes] [--once FILE] [--test-login]`。**未移植**: 画面、AI 書き換え、一斉配信、逆方向取得、Git 連携、プロファイル(SQLite)。Python 版は検証が済むまで残す。
**English**: `rust/` holds the Rust port of the core: watching with debounce, FTP/FTPS (incl. ACCT), backup before overwrite, upload only if newer, anchor sync (approvals use the same signature as the Python version) and exclude/include rules. Two end-to-end tests against a real FTP server (libunftp) pass (2026-12-12). Usage: `cargo run -- -c config.json [--assume-yes] [--once FILE] [--test-login]`. **Not ported yet**: GUI, AI rewrite, multi-deploy, reverse download, Git assist, SQLite profiles. The Python version stays until verified.

- 2026-12-12: 規則の単体試験6件を追加(計8件成功) / 6 scope unit tests added (8 pass in total).

- 2026-12-12: 逆方向取得 `--download` を実装(通し試験あり、計9件成功) / reverse download `--download` implemented (9 tests pass).

- 2026-12-12: 一斉配信を実装(AI 書き換えを除く、計15件成功) / multi-deploy implemented without AI rewrite (15 tests pass).

- 2026-12-12: プロファイル(SQLite、Python 版と同じ表)を実装、単体13+通し6件成功 / SQLite profiles implemented (13 unit + 6 e2e tests pass).

- 2026-12-12: Python 版の profiles.db と相互に読み書きできることを実測 / verified two-way compatibility with the Python profiles.db.

- 2026-12-12: Rust 版のインストーラーを追加、インストール/アンインストールを実測 / CLI installer added; install and uninstall measured.
