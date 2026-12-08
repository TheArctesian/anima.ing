# Record: research pass for Wardrobe (XP-12), 2026-12-05

| Item | Value |
| --- | --- |
| Document | A record of one research pass. It adds no requirement and decides nothing (PLN-010). |
| Extension | XP-12 Wardrobe: [extensions-plan.md](../../plans/extensions-plan.md) Section 4.13; work item [XP-12](../../work-items/extensions/XP-12.md) |
| Date | 2026-12-05 |
| Method | Public pages and public repositories only, read on 2026-12-05. No account, sign-up, trial, form, login or download. |
| Owner of the result | [extensions-plan.md](../../plans/extensions-plan.md) Section 4.13 and Section 7 (no open row) |
| Language | ASD-STE100 Simplified Technical English (STE) |

On 2026-12-05 the operator stopped all extension decisions, because the extensions had no research passes. This record is the research pass for Wardrobe (XP-12). It covers the Apple Vision cut-out, background removal on the operator's own hardware, and open-weight vision models for the fields of WAR-002. It also covers the care symbol systems and the competitors.

## 1. Rules of this pass

- Public pages and public repositories only. No account was made and nothing was downloaded.
- No price, cost or funding amount is written here (R-434). "Free", "paid" and "needs an account" are the only words of money.
- Licence names are quoted from each repository or model card. This record is not legal advice and does not interpret a licence or terms.
- This record adds no requirement (PLN-010). The owner of each requirement is the plan.
- GitHub repositories were read with `gh api` (repository, licence, readme and single files). No repository was cloned.
- Apple pages were read from the public data file of each documentation page. Model cards were read from the public Hugging Face model API and the card text. No model file was downloaded.

## 2. What was read

| No. | Source | Address | Read on | What it gave |
| --- | --- | --- | --- | --- |
| 1 | Plan, Sections 2.9 and 4.13 | [extensions-plan.md](../../plans/extensions-plan.md) | 2026-12-05 | VIS-001 to VIS-004, WAR-001 to WAR-008, the row of OD-E4 |
| 2 | Work item XP-12 | [XP-12.md](../../work-items/extensions/XP-12.md) | 2026-12-05 | "Done when", "Accounts and keys", the link to C1 and OD-E4 |
| 3 | Apple: VNGenerateForegroundInstanceMaskRequest | https://developer.apple.com/documentation/vision/vngenerateforegroundinstancemaskrequest | 2026-12-05 | Lowest versions, abstract |
| 4 | Apple: GenerateForegroundInstanceMaskRequest | https://developer.apple.com/documentation/vision/generateforegroundinstancemaskrequest | 2026-12-05 | Lowest versions, abstract |
| 5 | Apple: ImageAnalysisInteraction and its Subject | https://developer.apple.com/documentation/visionkit/imageanalysisinteraction | 2026-12-05 | Lowest versions, abstract |
| 6 | Apple: ImageAnalysisOverlayView and its Subject | https://developer.apple.com/documentation/visionkit/imageanalysisoverlayview | 2026-12-05 | Lowest versions, abstract |
| 7 | Apple: text requests | https://developer.apple.com/documentation/vision/vnrecognizetextrequest, https://developer.apple.com/documentation/vision/recognizetextrequest, https://developer.apple.com/documentation/vision/recognizedocumentsrequest | 2026-12-05 | Lowest versions, abstracts |
| 8 | Apple: VNClassifyImageRequest and VNGeneratePersonSegmentationRequest | https://developer.apple.com/documentation/vision/vnclassifyimagerequest, https://developer.apple.com/documentation/vision/vngeneratepersonsegmentationrequest | 2026-12-05 | Lowest versions, abstracts |
| 9 | rembg repository | https://github.com/danielgatis/rembg | 2026-12-05 | Licence, ways to run it, the model list with sources, the default model, the cloud backends |
| 10 | Repositories of the models that rembg names | https://github.com/xuebinqin/U-2-Net, https://github.com/xuebinqin/DIS, https://github.com/ZhengPeng7/BiRefNet, https://github.com/levindabhi/cloth-segmentation, https://github.com/facebookresearch/segment-anything, https://github.com/SkyTNT/anime-segmentation, https://github.com/PramaLLC/BEN3 | 2026-12-05 | Licence of each |
| 11 | Model cards of BRIA and BiRefNet | https://huggingface.co/briaai/RMBG-2.0, https://huggingface.co/briaai/RMBG-1.4, https://huggingface.co/ZhengPeng7/BiRefNet | 2026-12-05 | Licence fields, gate. The RMBG-2.0 card text: Not read, HTTP 401 (gated) |
| 12 | Model cards of vision-language models | https://huggingface.co/Qwen/Qwen2.5-VL-7B-Instruct, https://huggingface.co/Qwen/Qwen2.5-VL-3B-Instruct, https://huggingface.co/Qwen/Qwen3-VL-8B-Instruct, https://huggingface.co/microsoft/Florence-2-large, https://huggingface.co/vikhyatk/moondream2, https://huggingface.co/HuggingFaceTB/SmolVLM2-2.2B-Instruct | 2026-12-05 | Licence fields, sizes, tasks |
| 13 | GINETEX: Care labelling | http://www.ginetex.net/GB/labelling/labelling.asp, https://www.ginetex.net/gb/labelling/care-labelling | 2026-12-05 | Trademark note, ISO 3758:2023 news |
| 14 | GINETEX: Care symbols | https://www.ginetex.net/gb/labelling/care-labelling/care-symbols | 2026-12-05 | Not read: the address gave an error page |
| 15 | ISO 3758 | https://www.iso.org/standard/72485.html | 2026-12-05 | Not read: HTTP 403 |
| 16 | ASTM D5489-25 | https://store.astm.org/d5489-25.html | 2026-12-05 | Title, state, scope, the FTC note. The page `astm.org/d5489-18.html` gave HTTP 403 |
| 17 | Wikipedia: ISO 3758 | https://en.wikipedia.org/wiki/ISO_3758 | 2026-12-05 | Symbol groups, national variants (secondary source) |
| 18 | Indyx | https://www.myindyx.com/ | 2026-12-05 | How a garment is added, free or paid |
| 19 | Whering | https://whering.co.uk/ | 2026-12-05 | How a garment is added, free or paid |
| 20 | Acloset | https://www.acloset.app/ | 2026-12-05 | How a garment is added |
| 21 | Stylebook | https://www.stylebookapp.com/ | 2026-12-05 | Platforms only |
| 22 | App Store listings (search API) | https://itunes.apple.com/search?term=stylebook&entity=software (also `acloset`, `indyx`, `whering`) | 2026-12-05 | Listing text, free or paid, lowest iOS |
| 23 | wardrowbe repository | https://github.com/Anyesh/wardrowbe | 2026-12-05 | Licence, readme: model use |
| 24 | Libre Closet repository | https://github.com/Lazztech/Libre-Closet | 2026-12-05 | Licence, readme, `package.json` |
| 25 | background-removal-js repository | https://github.com/imgly/background-removal-js | 2026-12-05 | Licence |
| 26 | wardrobe-hq repository | https://github.com/wardrobe-hq/wardrobe | 2026-12-05 | Licence, readme: rembg server |
| 27 | Open Wardrobe repository | https://github.com/tandpfun/wardrobe | 2026-12-05 | Licence, readme: hosted model use |

## 3. Facts

### 3.1 Apple Vision and VisionKit

| API | Framework | Lowest iOS | Lowest macOS | Abstract (paraphrase) |
| --- | --- | --- | --- | --- |
| `VNGenerateForegroundInstanceMaskRequest` | Vision | 17.0 | 14.0 | Makes an instance mask of prominent objects, to separate them from the background |
| `GenerateForegroundInstanceMaskRequest` | Vision (Swift interface) | 18.0 | 15.0 | The same task |
| `ImageAnalysisInteraction.Subject` | VisionKit | 17.0 | Not listed (Mac Catalyst 17.0) | An area that the framework finds as a main focal point |
| `ImageAnalysisOverlayView.Subject` | VisionKit | Not listed | 14.0 | The same, for a macOS view |
| `ImageAnalysisInteraction`, `ImageAnalysisOverlayView` | VisionKit | 16.0 | 13.0 | Interaction with text, barcodes and other objects in an image |
| `VNGeneratePersonSegmentationRequest` | Vision | 15.0 | 12.0 | A matte of a person in the image |
| `VNClassifyImageRequest` | Vision | 13.0 | 10.15 | Classifies an image |
| `VNRecognizeTextRequest` | Vision | 13.0 | 10.15 | Finds and reads text in an image |
| `RecognizeTextRequest` | Vision (Swift interface) | 18.0 | 15.0 | Reads text in an image |
| `RecognizeDocumentsRequest` | Vision | 26.0 | 26.0 | Reads a document and its structure |

- The pages list the same requests also for tvOS and visionOS. `GenerateForegroundInstanceMaskRequest` also lists watchOS 27.0.
- The pages read name no request for the colour of an object.

### 3.2 Background removal on the operator's hardware: rembg

- rembg: MIT. Title line: "MIT License" (read 2026-12-05).
- It runs as a command: `i` for one file, `p` for a folder, `s` for an HTTP server, `b` for a pixel stream.
- It also runs as a Python library and in a container image with GPU support.
- The default model is `bria-rmbg` (RMBG-2.0). The readme gives its size as about 1.02 GB, at 1024 x 1024 pixels.
- The readme also names two cloud backends, `withoutbg` and `atlascloud`. It says that these send the images to the servers of those companies.
- The readme says that model weights carry their own licences, apart from the licence of rembg.
- The model `u2net_cloth_seg` parses the clothes in a portrait into three classes: upper body, lower body and full body.

| rembg model names | Source that rembg names | Licence as read on 2026-12-05 |
| --- | --- | --- |
| `u2net`, `u2netp`, `u2net_human_seg`, `silueta` | xuebinqin/U-2-Net | Apache-2.0. Title lines: "Apache License", "Version 2.0, January 2004" |
| `u2net_cloth_seg` | levindabhi/cloth-segmentation (archived) | MIT. Title line: "MIT License" |
| `isnet-general-use` | xuebinqin/DIS | Apache-2.0. Title lines: "Apache License", "Version 2.0, January 2004" |
| `isnet-anime` | SkyTNT/anime-segmentation | Apache-2.0. Title lines: "Apache License", "Version 2.0, January 2004" |
| `sam` | facebookresearch/segment-anything | Apache-2.0. Title lines: "Apache License", "Version 2.0, January 2004" |
| `birefnet-*` | ZhengPeng7/BiRefNet | MIT. Title line: "MIT License". Card field `license`: `mit` |
| `ben3` | PramaLLC/BEN3 | The GitHub API found no licence file (HTTP 404). The readme says "released under the MIT License, subject to applicable third-party licensing terms". The rembg readme says the weights include the DINOv3 encoder, under the DINOv3 License. |
| `bria-rmbg` (default) | briaai/RMBG-2.0 | Card fields: `license: other`, `license_name: bria-rmbg-2.0`, `license_link` to the Creative Commons BY-NC 4.0 deed. Download is gated by a form that asks for a name, an email and a company. |
| Not in rembg | briaai/RMBG-1.4 | Card fields: `license: other`, `license_name: bria-rmbg-1.4`, `license_link` to a BRIA licence agreement page. |

### 3.3 Open-weight vision models for category, colour, brand and care label (WAR-002)

| Model (card) | Card licence field, as read on 2026-12-05 | Size on the card | Tasks that the card names |
| --- | --- | --- | --- |
| Qwen2.5-VL-7B-Instruct | `apache-2.0` | Family of 3, 7 and 72 billion parameters | Object location as boxes or points with JSON output; structured output of scans, forms and tables; OCR benchmarks |
| Qwen2.5-VL-3B-Instruct | `license_name: qwen-research`. Title line of its LICENSE: "Qwen RESEARCH LICENSE AGREEMENT" | 3 billion | As above |
| Qwen3-VL-8B-Instruct | `apache-2.0` | 8 billion | Not read |
| Florence-2-large | `mit`. Title line of its LICENSE: "MIT License" | 0.77 billion (base: 0.23 billion) | Task prompts `<OCR>`, `<CAPTION>` and `<OD>` (object detection) |
| moondream2 | `apache-2.0` | Not read | Caption, visual query, object detection |
| SmolVLM2-2.2B-Instruct | `apache-2.0` | 2.2 billion | Captions, visual questions, text transcription from images |

- The cards read name no garment task, no brand task and no care-label task.

### 3.4 Care symbol systems

- ISO 3758 has the title "Textiles — Care labelling code using symbols". A GINETEX news item says ISO 3758:2023 is the fourth edition and replaces ISO 3758:2012.
- GINETEX says that the care symbols are registered trademarks in most countries. It says that it owns them with COFREET.
- GINETEX says that a company signs a licence agreement with GINETEX before it reproduces or uses the symbols. It says that wrong use can lead to legal action.
- ASTM D5489-25 has the title "Standard Guide for Care Symbols for Care Instructions on Textile Products". The store page shows it as active, last updated 2025-08-01.
- Its scope gives a uniform system of symbols for care instructions on textile products. The store page says that the FTC Care Labeling Rule recognizes Guide D5489-96c.
- Wikipedia gives five symbol groups: washing (a tub), bleaching (a triangle), drying (a square), ironing (an iron) and professional care (a circle).
- Wikipedia also says that the North American washing symbol shows temperature with dots. The international symbol shows degrees Celsius in the tub.

## 4. Competitors

| Product | Licence or terms | How it gets the data | What Anima can learn |
| --- | --- | --- | --- |
| Indyx | Free app; paid membership and stylist services | A photo with automatic background removal and AI tags. Forwarded shopping receipts. Pasted product links. Retailer flat-lay images. An in-home photo service in some US cities. | A receipt or a product link gives a clean photo and fields without a cut-out. |
| Whering | Free (site and App Store listing) | A photo with background removal. A search of its own product database. Images from retailer websites, inside the app. | A product database replaces a photo for a bought item. |
| Acloset | Free with limits (the listing names subscription plans) | AI from one photo, also several garments in one mirror photo. Past purchases from online stores or order emails. A Chrome extension fills category, colour, season and pattern. | One photo can give many garments. |
| Stylebook | Paid (App Store) | AI background removal. Photos by drag and drop. Clips from store websites. Images made by AI from text. | The cut-out is the main way to add, as in WAR-001. |
| wardrowbe | MIT. Title line: "MIT License" | A photo upload. A vision model reads colours, patterns and styles through Ollama or any OpenAI-compatible API. The readme example uses a Gemma 3 model in Ollama. | One OpenAI-compatible address can point at a model that the operator runs. |
| Libre Closet | AGPL-3.0. Title lines: "GNU AFFERO GENERAL PUBLIC LICENSE", "Version 3, 19 November 2007" | A photo upload or the camera. Background removal on upload with `@imgly/background-removal` (AGPL-3.0). Fields: name, category, brand, size, colours, washing details, acquisition date. | A cut-out library that runs in the web client. |
| wardrobe-hq/wardrobe | AGPL-3.0. Title lines: "GNU AFFERO GENERAL PUBLIC LICENSE", "Version 3, 19 November 2007" | A photo on a neutral background. An optional rembg server removes the background. Labels by category (type, season, colour, body part). | rembg runs as a separate server beside the application. |
| Open Wardrobe (tandpfun/wardrobe) | MIT. Title line: "MIT License" | The OpenAI Responses API finds each garment in a photo. The OpenAI Images API makes the cut-out. It needs an OpenAI key. | A design that sends each photo to a hosted provider. |

## 5. Risks

- The cut-out API needs macOS 14 or iOS 17. An older client and a browser client have no Apple cut-out.
- The default model of rembg is RMBG-2.0. Its card licence fields differ from the MIT licence of rembg, and its download needs a form. A setup that keeps the defaults uses that model.
- rembg has two cloud backends. A wrong setting sends a garment photo to a different company.
- The BEN3 weights include an encoder with its own licence, as the rembg readme says.
- No model card read names a garment, brand or care-label task. No record of accuracy on clothes exists in this pass.
- A care label can use the international symbols or the North American symbols. One photo can show both.
- GINETEX says the care symbols are trademarks and names a licence agreement for their use. This record does not interpret that statement for a symbol picture in the Anima page.
- Competitors also add garments from receipts and product links. WAR-001 names only the photo path.

## 6. Open decisions

No open row of Section 7 names this extension.

### OD-E4, decided by the operator on 2026-12-04

The operator decided OD-E4 on 2026-12-04: no model of a different provider. The extraction uses a vision model that the operator runs or that Anima.ing offers; otherwise it runs on the client. On this branch, VIS-003, the Section 7 row of OD-E4 and the "Accounts and keys" line of XP-12 still have the older text.

Facts that bear on it:

- On the client: Apple gives the cut-out (macOS 14, iOS 17), text recognition (macOS 10.15, iOS 13) and image classification (macOS 10.15, iOS 13). These cover WAR-001 and part of WAR-002 on Apple clients.
- In a web client: `@imgly/background-removal` (AGPL-3.0) removes the background in Libre Closet.
- On the operator's hardware: rembg (MIT) runs as a command, a library or an HTTP server. Its default model and the licence fields of each model are in 3.2.
- rembg also has the cloud backends `withoutbg` and `atlascloud`. Each sends the image to a different company.
- For the fields of WAR-002: four model families with card licence fields are in 3.3. The cards name no garment or care-label task.
- For a model that Anima.ing offers, this record gives the licence fields of each model and does not interpret them.

Questions that it opens:

- Does Anima turn off the rembg cloud backends when it runs rembg?
- Which licence fields of 3.2 and 3.3 does the operator accept for a model that Anima.ing offers?
- What does a client without the Apple cut-out do: wait for a model that the operator runs, or use a web library?

Questions for the launch brief (ENG-012):

1. Which clients add a garment: macOS 14 or later, iOS 17 or later, a browser? Which path does each use for the cut-out?
2. Does the hub ever make the cut-out, or does only the client make it (VIS-002 is for Class A; Wardrobe is Class C)?
3. If rembg is used, which model? How does the setup keep the cloud backends off?
4. Which model, run by the operator or offered by Anima.ing, proposes category, colour and brand (WAR-002)? C1 owns the shared vision serving: which model does C1 give?
5. Does the client propose colours from the pixels of the mask, or from the model?
6. Which care symbol system does the extraction read: ISO 3758 (GINETEX), ASTM D5489, or both? Does it store a symbol as a code or as text?
7. Does the page show pictures of care symbols? If it does, what does the GINETEX trademark note mean for Anima (a question for the operator, not legal advice)?
8. Does the operator have garment data in a different wardrobe application to import (EXT-000)? This pass did not look for export functions of the competitors.
9. Do receipts in Money (WAR-008) give a second way to add a garment, as Indyx and Acloset do? This is a question for the plan; this record adds no requirement.

## 7. Not verified

- The Apple requests of 3.1 run on the device with no network request (the pages read do not say).
- `VNGenerateForegroundInstanceMaskRequest` is the request behind the "subject lift" of WAR-001 (the abstract only describes the mask).
- The Apple cut-out works on Intel Macs with macOS 14 (the pages read do not say).
- The five symbol groups and the dot and Celsius forms of the washing symbol (Wikipedia only; the ISO page gave HTTP 403).
- Japan uses the GINETEX symbols (a 2016 press release title cited by Wikipedia).
- Acloset removes the background (user reviews only; its site does not name it).
- Each competitor needs an account (not read).
- The size of moondream2 and the tasks of Qwen3-VL-8B (not read).
