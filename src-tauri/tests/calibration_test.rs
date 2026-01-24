use whiskey_lib::calibration::{
    CalibrationSample, CalibrationStatus, calculate_wer, CALIBRATION_SENTENCES,
};

#[test]
fn test_wer_with_real_sentences() {
    // Perfect transcription
    let wer = calculate_wer(CALIBRATION_SENTENCES[0], CALIBRATION_SENTENCES[0]);
    assert_eq!(wer, 0.0);

    // Minor error (one word different)
    let wer = calculate_wer(
        "The quick brown fox jumps over the lazy dog.",
        "The quick brown fox jumps over a lazy dog.",
    );
    assert!(wer > 0.0 && wer < 0.2, "WER should be small for minor error: {}", wer);

    // Case insensitive
    let wer = calculate_wer(
        "THE QUICK BROWN FOX",
        "the quick brown fox",
    );
    assert_eq!(wer, 0.0);
}

#[test]
fn test_calibration_sample_serialization() {
    let sample = CalibrationSample {
        sentence_id: 0,
        expected_text: CALIBRATION_SENTENCES[0].to_string(),
        audio_samples: vec![0.1, 0.2, 0.3],
    };

    let json = serde_json::to_string(&sample).unwrap();
    let deserialized: CalibrationSample = serde_json::from_str(&json).unwrap();

    assert_eq!(deserialized.sentence_id, 0);
    assert_eq!(deserialized.expected_text, CALIBRATION_SENTENCES[0]);
    assert_eq!(deserialized.audio_samples.len(), 3);
}

#[test]
fn test_calibration_status_variants() {
    let statuses = [
        CalibrationStatus::Pending,
        CalibrationStatus::Running,
        CalibrationStatus::Complete,
        CalibrationStatus::Failed,
    ];

    for status in statuses {
        let json = serde_json::to_string(&status).unwrap();
        let deserialized: CalibrationStatus = serde_json::from_str(&json).unwrap();
        assert_eq!(status, deserialized);
    }
}
