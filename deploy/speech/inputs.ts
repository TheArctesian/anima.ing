// What the archive of `anima_speech` takes from others (contracts/compute/voice-models.md, Section 7): the libraries of
// sherpa-onnx, and the licence of each project whose code is in them. The list of projects is the one of `cmake/` of
// sherpa-onnx at this version. A new version of sherpa-onnx needs a new look at that list, and at the layout in
// crates/anima-speech/src/recognizer/library.rs.
export interface Input { name: string; address: string; sha256: string }

const RAW = "https://raw.githubusercontent.com";

export const LIBRARIES: Input = {
  name: "sherpa-onnx-v2.0.4-osx-arm64-shared-no-tts",
  address: "https://github.com/k2-fsa/sherpa-onnx/releases/download/v2.0.4/sherpa-onnx-v2.0.4-osx-arm64-shared-no-tts.tar.bz2",
  sha256: "3cc8adbcccd438e6246c830ad27dff1bae7606fe83353a0af513b4c920dda824",
};

/** The files of `lib/` that the program loads. */
export const LIBRARY_FILES = ["libonnxruntime.dylib", "libsherpa-onnx-c-api.dylib"];

export const LICENCES: Input[] = [
  { name: "sherpa-onnx 2.0.4", address: `${RAW}/k2-fsa/sherpa-onnx/v2.0.4/LICENSE`, sha256: "cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30" },
  { name: "ONNX Runtime 1.28.2", address: `${RAW}/microsoft/onnxruntime/v1.28.2/LICENSE`, sha256: "2f07c72751aed99790b8a4869cf2311df85a860b22ded05fa22803587a48922c" },
  { name: "ONNX Runtime 1.28.2, its third parties", address: `${RAW}/microsoft/onnxruntime/v1.28.2/ThirdPartyNotices.txt`, sha256: "0e07b95f3a8d6230037707c5c4a2b554d12c4cb67369669ac255635528ffcee2" },
  { name: "kaldi-native-fbank 1.23.3", address: `${RAW}/csukuangfj/kaldi-native-fbank/v1.23.3/LICENSE`, sha256: "cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30" },
  { name: "kaldi_native_io 1.23.2", address: `${RAW}/csukuangfj/kaldi_native_io/v1.23.2/LICENSE`, sha256: "a682d6efd1ee5dee08a8e405c233c2c198ea70ae0718129daa83ab58cfe31c5d" },
  { name: "KISS FFT febd4cae", address: `${RAW}/mborgerding/kissfft/febd4caeed32e33ad8b2e0bb5ea77542c40f18ec/COPYING`, sha256: "a2840585f8411be8e6826a31ef15ae65c950bd74a2437a73b013398a934ad0c6" },
  { name: "KISS FFT febd4cae, the text of its licence", address: `${RAW}/mborgerding/kissfft/febd4caeed32e33ad8b2e0bb5ea77542c40f18ec/LICENSES/BSD-3-Clause`, sha256: "4d6bcab46f27d6d0c878e8305d4bdcfe040d52bf6656b9771f04c9fb9902c0ed" },
  { name: "OpenFst 1.8.5", address: `${RAW}/csukuangfj/openfst/v1.8.5-2026-11-21/COPYING`, sha256: "4300529197035fd3452350718a0b8cee984e9412c9932d7f35fcde849fc97a4b" },
  { name: "utf8proc 2.12.0", address: `${RAW}/JuliaStrings/utf8proc/v2.12.0/LICENSE.md`, sha256: "3b510150d34f248a221bb88e1d811238d6c6c18b51231822c42974c39bb07256" },
  { name: "kaldifst 1.9.2", address: `${RAW}/k2-fsa/kaldifst/v1.9.2/LICENSE`, sha256: "a682d6efd1ee5dee08a8e405c233c2c198ea70ae0718129daa83ab58cfe31c5d" },
  { name: "kaldi-decoder 0.6.5", address: `${RAW}/k2-fsa/kaldi-decoder/v0.6.5/LICENSE`, sha256: "cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30" },
  { name: "kaldi-hmm-gmm 1.4.0", address: `${RAW}/csukuangfj/kaldi-hmm-gmm/v1.4.0/LICENSE`, sha256: "a682d6efd1ee5dee08a8e405c233c2c198ea70ae0718129daa83ab58cfe31c5d" },
  { name: "simple-sentencepiece 0.7", address: `${RAW}/pkufool/simple-sentencepiece/v0.7/LICENSE`, sha256: "c71d239df91726fc519c6eb72d318ec65820627232b2f796219e87dcf35d0ab4" },
  { name: "JSON for Modern C++ 3.12.0", address: `${RAW}/nlohmann/json/v3.12.0/LICENSE.MIT`, sha256: "46a65cffd1ea955132d95a8dd921640714a8d6b537d2e4e482d31145ae95b603" },
  { name: "hclust-cpp 2026-02-25", address: `${RAW}/csukuangfj/hclust-cpp/2026-02-25/LICENSE`, sha256: "e361d842da1d290351860ad6dcce2673a1e42e4f873a3ae1ff4eb92c6adaa882" },
  { name: "Eigen 5.0.1 (source: https://gitlab.com/libeigen/eigen)", address: "https://gitlab.com/libeigen/eigen/-/raw/5.0.1/COPYING.MPL2", sha256: "66a3107d5ad6a058aab753eaac2047ccb2ed0e39465dd0fe5844da3e300d5172" },
];
