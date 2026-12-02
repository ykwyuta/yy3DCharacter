# Koharu の画像生成プロンプト

Codex の組み込み ImageGen で生成しました。最初の全身イラストを参照して9方向の設定画を作成し、視点とキャプションを調整しました。

## 全身イラスト

```text
Use case: stylized-concept.
Asset: original full-body Japanese anime character model reference for 3D sculpting, single portrait image.
Subject: Koharu, a cute clearly adult woman with a warm small closed-mouth smile, large almond-shaped honey-amber eyes, light peach skin, and chin-length chestnut-copper bob with softly curved inward ends, layered side-swept bangs, and two short parallel butter-gold barrettes at her left temple (viewer right in the front view). No ponytail, no long hair. A dusty teal elbow-sleeve blouse with a small ivory rounded Peter Pan collar and ivory rolled cuffs, a simple high-waisted ink-navy A-line skirt ending above the knees with six broad subtle pleats, ivory mid-calf socks, warm dark brown Mary Jane shoes with one strap and a tiny gold buckle. No other accessories. Cute and wholesome original design.
Framing: show head through both shoes, centered with generous margins. Standing symmetrically in a relaxed modeling A-pose, straight knees and arms lowered diagonally outward about 25 degrees from vertical, palms toward thighs. Slight front three-quarter angle, near-orthographic, eye-level. Approx. 5.5 heads tall, soft natural body proportions.
Style: polished hand-drawn contemporary Japanese anime character design. Refined clean linework, matte flat local colors and restrained cel shading to show shape, clearly readable individual garments and edges. Uniform light warm-gray studio backdrop, tiny diffuse ground shadow. No text, labels, inset, diagrams or watermark.
```

## 9方向の設定画

```text
Use case: stylized-concept. Create one professional anime model-sheet image, a nine-view 3D modeling turnaround of Koharu. Image 1 is the absolute character design reference. Preserve the adult woman's identity, anatomy, gentle smile, exact haircut (copper chestnut inward-curving bob and heavy side-swept bang), amber anime eyes, two short gold bars at her own left temple only, dusty teal blouse with ivory rounded collar and rolled cuffs, ink navy pleated skirt, ivory calf socks and dark brown Mary Janes. Copy the reference's 2D Japanese anime linework and local colors. All 9 panels show precisely the same person frozen in an A pose, knees straight, arms held ~25 degrees out, with the camera moving around her; never move or mirror the hair clips. Plain very light warm gray backdrop, uniform framing and light.
Layout is exactly 3 columns by 3 rows, one complete figure in each equal cell, with generous gutters. Eight level orthographic orbital views followed by an elevated view. Reading left to right: row 1 FRONT at 0 degrees (both eyes, both shoes front), FRONT 3/4 at 45 (nose points left on page), PROFILE at 90 (nose points left, one eye); row 2 REAR 3/4 at 135 (almost all back, back of head), BACK at 180 (only back of head, no face whatsoever, both heels), OPPOSITE REAR 3/4 at 225 (almost all back), row 3 OPPOSITE PROFILE at 270 (nose points right, one eye), OPPOSITE FRONT 3/4 at 315 (nose points right), HIGH FRONT (camera above the figure at 55 degrees looking down; clear crown and top surfaces). Side profiles are exact, never rotate body separately from head. Rear views show the back of the dark skirt and teal blouse and solid copper bob with no facial features. The two profiles, two front three-quarter views and two rear three-quarter views must turn toward opposite edges; the hair clips stay on the same anatomical side. Place small readable angle captions underneath each figure in this exact order: "0° FRONT", "45° FRONT 3/4", "90° PROFILE", "135° REAR 3/4", "180° BACK", "225° REAR 3/4", "270° PROFILE", "315° FRONT 3/4", "HIGH FRONT". No extra title, props, panels or cropped body parts. Modeling reference, not a scene.
```

## 正面のラベルと背面斜めの調整

```text
Use case: precise-object-edit. Edit Image 1, a nine-angle anime turnaround of Koharu. Preserve all nine cells, current layout, plain background, colors, identical original adult woman, small gold barrettes only at her own left temple, and outfit. Fix only these accuracy issues. (1) In the bottom caption of the top-left cell use the exact characters "0° FRONT", with a clear R in FRONT. (2) In the middle row, keep the center drawing as the straight back view; make the left and right drawings visibly genuine and opposite 45-degree rear three-quarter angles by showing more of the visible side plane of the blouse, the sides of the shoes, and farther shoulder partly occluded. In the left cell her toes point left like the profile above, in the right cell her toes point right like the opposite profile below. Both keep the back of the head mostly visible and the same pose and outfit. All other drawings and captions must remain as provided.
```

## 背面斜めの角度表記の修正

```text
Use case: precise-object-edit. On this existing nine-panel Koharu anime turnaround, change ONLY two numeric captions, never alter the art or composition. The caption under the middle-row LEFT illustration should read exactly "225° REAR 3/4". The caption under the middle-row RIGHT illustration should read exactly "135° REAR 3/4". This swaps the two numbers to match the side of the model visible to the viewer. Keep the center "180° BACK" caption, all seven other captions, all nine full-body figures, their identity, pose, angle, hairpins, outfit, background, the three-by-three grid, and line quality exactly in place.
```
