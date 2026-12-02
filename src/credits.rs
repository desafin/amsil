//! Sources of the models the AI features use. The "AI info" window and each panel's one-line note
//! use this.
//! Must match "AI features and sources" in the READMEs (Korean, English); a test checks it.

/// A feature that uses a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feature {
    Denoise,
    Mask,
    Recommend,
    Skin,
}

/// Where one AI model comes from.
pub struct Credit {
    pub feature: Feature,
    /// Feature name (Korean, English).
    pub name: (&'static str, &'static str),
    pub model: &'static str,
    /// Who made it.
    pub by: &'static str,
    pub license: &'static str,
    /// The repository or model description the maker published.
    pub source: &'static str,
    pub paper: Option<&'static str>,
    /// Where this program downloads the model file from (Korean, English).
    pub from: (&'static str, &'static str),
    /// Things to know (Korean, English).
    pub note: (&'static str, &'static str),
}

pub const DENOISE: Credit = Credit {
    feature: Feature::Denoise,
    name: ("노이즈 제거", "Noise reduction"),
    model: "RawNIND UtNet2",
    by: "Benoit Brummer (UCLouvain)",
    license: "GPL-3.0",
    source: "https://github.com/trougnouf/rawnind_jddc",
    paper: Some("https://arxiv.org/abs/2501.08924"),
    from: (
        "darktable-ai 릴리스 release-5.6.0 (darktable 5.6이 쓰는 것과 같은 파일)",
        "darktable-ai release release-5.6.0 (the same file darktable 5.6 uses)",
    ),
    note: (
        "실제 카메라로 찍은 노이즈 있는 사진과 깨끗한 사진의 쌍(RawNIND, CC BY 4.0 / CC0)으로 학습한 모델입니다.",
        "Trained on RawNIND: pairs of noisy and clean photos taken with real cameras (CC BY 4.0 / CC0).",
    ),
};

pub const MASK: Credit = Credit {
    feature: Feature::Mask,
    name: ("마스크", "Masks"),
    model: "Segment Anything 2.1 (Hiera Small)",
    by: "Meta",
    license: "Apache-2.0",
    source: "https://github.com/facebookresearch/sam2",
    paper: Some("https://arxiv.org/abs/2408.00714"),
    from: (
        "darktable-ai 릴리스 release-5.6.0 (ONNX로 바꾼 것)",
        "darktable-ai release release-5.6.0 (converted to ONNX)",
    ),
    note: (
        "모델 가중치는 Apache-2.0이지만, 학습에 쓰인 데이터 가운데 SA-1B에는 Meta의 연구용 라이선스가 따로 있습니다.",
        "The weights are Apache-2.0, but SA-1B, part of the training data, has a separate research-only licence from Meta.",
    ),
};

pub const RECOMMEND: Credit = Credit {
    feature: Feature::Recommend,
    name: ("프리셋 추천", "Preset suggestions"),
    model: "CLIP ViT-B/32",
    by: "OpenAI",
    license: "MIT",
    source: "https://github.com/openai/CLIP",
    paper: Some("https://arxiv.org/abs/2103.00020"),
    from: (
        "Hugging Face Xenova/clip-vit-base-patch32 (ONNX로 바꾼 것. 이미지 인코더만 씁니다)",
        "Hugging Face Xenova/clip-vit-base-patch32 (converted to ONNX; only the image encoder is used)",
    ),
    note: (
        "사진을 \"a photo of food\" 같은 문장과 견주어 무엇을 찍은 것인지 가늠합니다.",
        "Guesses what a photo shows by comparing it with sentences such as \"a photo of food\".",
    ),
};

pub const SKIN: Credit = Credit {
    feature: Feature::Skin,
    name: ("피부 보정", "Skin retouch"),
    model: "MediaPipe selfie multiclass 256×256",
    by: "Google",
    license: "Apache-2.0",
    source: "https://ai.google.dev/edge/mediapipe/solutions/vision/image_segmenter",
    paper: None,
    from: (
        "Hugging Face senty-au/selfie_multiclass_256x256-ONNX (ONNX로 바꾼 것)",
        "Hugging Face senty-au/selfie_multiclass_256x256-ONNX (converted to ONNX)",
    ),
    note: (
        "피부를 찾는 데만 씁니다. 보정 자체는 신경망이 아니라 흐림 계산으로 합니다. 바꾼 파일이 Google의 원본과 같은 결과를 내는 것을 확인했습니다.",
        "Used only to find skin; the retouch itself is done with blurs, not a neural network. The converted file was checked to give the same results as Google's original.",
    ),
};

/// Sources of every AI feature.
pub const ALL: [&Credit; 4] = [&DENOISE, &MASK, &RECOMMEND, &SKIN];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ai_feature_names_its_model_maker_licence_and_source() {
        assert_eq!(
            ALL.len(),
            4,
            "noise reduction, masks, preset suggestions, skin retouch"
        );
        for credit in ALL {
            for text in [credit.model, credit.by, credit.license] {
                assert!(!text.trim().is_empty(), "{}", credit.model);
            }
            assert!(credit.source.starts_with("https://"), "{}", credit.model);
            assert!(
                credit
                    .paper
                    .is_none_or(|paper| paper.starts_with("https://arxiv.org/abs/")),
                "{}",
                credit.model
            );
        }
        let makers: Vec<&str> = ALL.iter().map(|credit| credit.by).collect();
        assert_eq!(
            makers,
            ["Benoit Brummer (UCLouvain)", "Meta", "OpenAI", "Google"]
        );
    }

    #[test]
    fn the_docs_give_the_same_sources_as_the_program() {
        // So the screen and the docs never say different things, the sources shown on screen must
        // appear verbatim in the AI models page too, in Korean and in English.
        let readmes = [
            (
                "docs/ko/ai-models.md",
                include_str!("../docs/ko/ai-models.md"),
            ),
            (
                "docs/en/ai-models.md",
                include_str!("../docs/en/ai-models.md"),
            ),
        ];
        for (file, readme) in readmes {
            for credit in ALL {
                let mut wanted = vec![credit.model, credit.by, credit.license, credit.source];
                wanted.extend(credit.paper);
                for text in wanted {
                    assert!(readme.contains(text), "missing from {file}: {text}");
                }
            }
        }
    }
}
