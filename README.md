# yy3DCharacter

プリセットからオリジナルの 3D キャラクターを作るデスクトップエディターです。パラメトリックメッシュ、GUI、ソフトウェア描画、GLB 書き出し、MCP サーバーを Rust で実装しています。Windows 版のウィンドウとファイルダイアログは Win32 API を直接使用します。

## 起動

Rust 1.85 以降の安定版と、その環境で Rust をビルドするためのツールチェーンが必要です。

```powershell
git clone https://github.com/ykwyuta/yy3DCharacter.git
cd yy3DCharacter
cargo build --release --locked
.\target\release\yy3dcharacter.exe
```

GUI は Windows 10（1703）以降が対象です。CLI と stdio MCP は Windows、Linux、macOS でビルドできる構成です。

## キャラクターを作る

1. 左から 5 種類のプリセットのいずれかを選びます。
2. 右の **Body** と **Face** で、身長、頭・肩・腰・脚の比率、あご、目、笑顔を調整します。
3. **Style** で髪型と服を選び、**Palette** で肌、髪、瞳、服など 6 色を設定します。名前の欄からキャラクター名を編集できます。
4. 3D ビューをドラッグすると回転し、ホイールで拡大・縮小します。**Front / Angle / Side / Face** で視点を切り替えられます。
5. **Save** で再編集用の `.yychar`、**Export GLB** で Blender などで使う `.glb` を保存します。

`Ctrl+N` で新規、`Ctrl+O` で開く、`Ctrl+S` で保存、`Ctrl+Shift+S` で別名保存、`Ctrl+E` で GLB 書き出し、`Ctrl+Z` / `Ctrl+Y` で取り消し・やり直しができます。数字キー `1` ～ `4` は視点を切り替えます。プリセットの変更も取り消せます。

### Koharu

オリジナルの設定画をもとに、片側の金色のヘアピン、赤茶のボブ、アーモンド形の目、丸襟のブラウスと紺のプリーツスカートを3Dで再現したプリセットです。GUI の **Koharu**、CLI の `new koharu`、MCP の `create_character` に `{"preset":"koharu"}` を指定して作成できます。髪型・衣装・目の形は他のプリセットでも選べます。

正面・横・背面の設定画を基準に体の比率と衣装の輪郭を調整しています。ブラウスの明暗はイラストから採取し、配色を編集できる頂点カラーとして GLB に含めています。スタジオのプレビューには輪郭線を加えています。

[全身イラスト](docs/koharu/concept.png) · [9方向の設定画](docs/koharu/turnaround.png) · [3Dプレビュー](docs/koharu/preview.png) · [編集用プロジェクト](docs/koharu/koharu.yychar) · [画像生成プロンプト](docs/koharu/prompts.md)

### Blender に読み込む

**ファイル → インポート → glTF 2.0 (.glb, .gltf)** から `.glb` を開きます。マテリアルプレビューで配色を確認でき、アーマチュアを選択してポーズモードに切り替えると、17 本のボーンで頭・胴体・腕・脚を動かせます。[Blender の glTF マニュアル](https://docs.blender.org/manual/en/5.0/addons/import_export/scene_gltf2.html)

初版はプリセットからの調整と基本的なボディリグに対応しています。指ボーン、表情アニメーション、テクスチャ描画、VRM 出力、Blender からの変更の取り込みは未実装です。

## CLI

```powershell
$app = '.\target\release\yy3dcharacter.exe'
& $app new solstice solstice.yychar
& $app inspect solstice.yychar
& $app preview solstice.yychar solstice.png
& $app export solstice.yychar solstice.glb
& $app studio solstice.yychar
```

`new`、`preview`、`export` で既存ファイルを上書きする場合は、末尾に `--force` を付けます。

## MCP

ローカルの stdio MCP クライアントから、キャラクターの生成、部分編集、画像での確認、保存、GLB 書き出しができます。`2026-07-28` の discovery と、`2025-11-25` および `2025-06-18` の initialize に対応しています。[MCP stdio 仕様](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/stdio)

クライアントが `mcpServers` 形式の場合の設定例です。実行ファイルと既存の作業フォルダーを、環境に合わせた絶対パスに変更してください。

```json
{
  "mcpServers": {
    "yy3dcharacter": {
      "command": "C:/tools/yy3dcharacter/target/release/yy3dcharacter.exe",
      "args": ["mcp", "C:/projects/characters"]
    }
  }
}
```

| ツール | 用途 |
| --- | --- |
| `list_presets` | プリセット ID と各設定値を取得 |
| `create_character` | `preset` と任意の `changes` からキャラクターを作成 |
| `update_character` | 受け取った `character` の一部を `changes` で更新 |
| `read_project` | `filename` で指定した `.yychar` を開く |
| `preview_character` | `character` の PNG を返す。視点は `studio`、`front`、`side`、`back`、`portrait` |
| `save_project` | `character` を `filename` に `.yychar` として保存 |
| `export_glb` | `character` を `filename` に `.glb` として書き出し |

AI への依頼例「Harbor をベースに瞳を `#72B7AF` に変更して、顔のプレビューを見せて。確認したら `harbor.yychar` と `harbor.glb` に保存して。」

出力された `.yychar` は GUI の **Open** から開けます。ファイルを扱うツールには作業フォルダー直下のファイル名を渡します。MCP で上書きする際は `overwrite: true` を指定します。
