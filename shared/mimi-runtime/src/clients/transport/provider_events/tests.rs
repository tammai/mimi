use super::*;

fn finish_contract_event(value: &serde_json::Value) -> RealtimeServerEvent {
    use RealtimeServerEvent::*;
    let text = || value["text"].as_str().unwrap().to_owned();
    let id = value["utteranceId"].as_u64();
    match value["kind"].as_str().unwrap() {
        "sourceDraft" => match id {
            Some(utterance_id) => SourceUtteranceDraft {
                utterance_id,
                text: text(),
                language: None,
            },
            None => SourceDraft {
                text: text(),
                language: None,
            },
        },
        "sourceFinal" => match id {
            Some(utterance_id) => SourceUtteranceFinal {
                utterance_id,
                text: text(),
                language: None,
            },
            None => SourceFinal {
                text: text(),
                language: None,
            },
        },
        "sessionFinished" => SessionFinished,
        _ => panic!("invalid synthetic ASR finish event"),
    }
}

#[tokio::test]
async fn recognition_finish_contracts_match_for_async_and_try_receive() {
    let fixtures: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../translation-contracts.json"
    )))
    .unwrap();
    let cases = fixtures["asrFinishBarrier"].as_array().unwrap();
    assert!(!cases.is_empty());
    for case in cases {
        for asynchronous in [false, true] {
            let (sender, mut receiver) = provider_event_channel();
            receiver.enable_recognition_finish_drain();
            for event in case["events"].as_array().unwrap() {
                if event["kind"] == "clear" {
                    sender.advance_content_revision();
                } else {
                    sender.send(finish_contract_event(event)).unwrap();
                }
            }
            for expected in case["expected"].as_array().unwrap() {
                let actual = if asynchronous {
                    tokio::time::timeout(
                        std::time::Duration::from_secs(1),
                        receiver.recv_with_revision(),
                    )
                    .await
                    .unwrap()
                    .unwrap()
                } else {
                    receiver.try_recv_with_revision().unwrap()
                };
                assert_eq!(
                    actual.event,
                    finish_contract_event(expected),
                    "{} asynchronous={asynchronous}",
                    case["id"]
                );
            }
            assert!(receiver.try_recv_with_revision().is_err(), "{}", case["id"]);
        }
    }
}

#[tokio::test]
async fn recognition_finish_drain_handles_waiting_receive_and_prioritizes_its_saved_finish() {
    let (sender, mut receiver) = provider_event_channel();
    receiver.enable_recognition_finish_drain();
    let draft = RealtimeServerEvent::SourceDraft {
        text: "Synthetic final tail.".into(),
        language: None,
    };
    let mut waiting = Box::pin(receiver.recv_with_revision());
    assert!(futures_util::poll!(&mut waiting).is_pending());
    sender.send(draft.clone()).unwrap();
    sender.send(RealtimeServerEvent::SessionFinished).unwrap();
    assert_eq!(waiting.await.unwrap().event, draft);

    // New reliable work cannot overtake the one terminal already removed
    // from the queue while its source tail was delivered.
    sender.send(RealtimeServerEvent::SessionUpdated).unwrap();
    assert_eq!(
        receiver.recv_with_revision().await.unwrap().event,
        RealtimeServerEvent::SessionFinished
    );
    assert_eq!(
        receiver.try_recv_with_revision().unwrap().event,
        RealtimeServerEvent::SessionUpdated
    );
    assert!(receiver.try_recv_with_revision().is_err());
}

#[test]
fn recognition_finish_drain_keeps_other_draft_lanes_and_normal_receivers_unchanged() {
    for (drain, draft) in [
        (
            false,
            RealtimeServerEvent::SourceDraft {
                text: "Synthetic source draft.".into(),
                language: None,
            },
        ),
        (
            true,
            RealtimeServerEvent::TranslationDraft("Synthetic translation.".into()),
        ),
        (
            true,
            RealtimeServerEvent::UtteranceText {
                utterance_id: "synthetic".into(),
                role: UtteranceRole::Source,
                text: "Synthetic stamped draft.".into(),
                is_final: false,
                language: None,
            },
        ),
    ] {
        let (sender, mut receiver) = provider_event_channel();
        if drain {
            receiver.enable_recognition_finish_drain();
        }
        sender.send(draft).unwrap();
        sender.send(RealtimeServerEvent::SessionFinished).unwrap();
        assert_eq!(
            receiver.try_recv_with_revision().unwrap().event,
            RealtimeServerEvent::SessionFinished
        );
        assert!(receiver.try_recv_with_revision().is_err());
    }
}

#[tokio::test]
async fn recognition_finish_drain_keeps_overflow_ahead_of_its_saved_finish() {
    for asynchronous in [false, true] {
        let (sender, mut receiver) = provider_event_channel_with_capacity(1);
        receiver.enable_recognition_finish_drain();
        sender
            .send(RealtimeServerEvent::SourceDraft {
                text: "Synthetic final tail.".into(),
                language: None,
            })
            .unwrap();
        sender.send(RealtimeServerEvent::SessionFinished).unwrap();
        assert!(matches!(
            receiver.try_recv_with_revision().unwrap().event,
            RealtimeServerEvent::SourceDraft { .. }
        ));
        sender.send(RealtimeServerEvent::SessionUpdated).unwrap();
        assert_eq!(
            sender.send(RealtimeServerEvent::SessionUpdated),
            Err(ProviderEventSendError::Backpressure)
        );
        let event = if asynchronous {
            receiver.recv_with_revision().await.unwrap()
        } else {
            receiver.try_recv_with_revision().unwrap()
        };
        assert_eq!(event.event, overflow_event());
        assert_eq!(
            receiver.try_recv_with_revision().unwrap().event,
            RealtimeServerEvent::SessionFinished
        );
    }
}

#[test]
fn withdrawal_discards_only_its_queued_source_draft_before_delivery() {
    let draft = |id| RealtimeServerEvent::SourceUtteranceDraft {
        utterance_id: id,
        text: "Synthetic source draft.".into(),
        language: None,
    };
    let withdrawal = RealtimeServerEvent::SubtitlePreviewWithdrawn {
        source_utterance_id: 2,
    };
    let (sender, mut receiver) = provider_event_channel();
    sender.send(draft(2)).unwrap();
    sender.send(withdrawal.clone()).unwrap();
    assert_eq!(receiver.try_recv().unwrap(), withdrawal);
    assert!(receiver.try_recv().is_err());

    let (sender, mut receiver) = provider_event_channel();
    sender.send(draft(3)).unwrap();
    let translation =
        RealtimeServerEvent::TranslationDraft("Synthetic older in-flight translation.".into());
    sender.send(translation.clone()).unwrap();
    sender.send(withdrawal.clone()).unwrap();
    assert_eq!(receiver.try_recv().unwrap(), withdrawal);
    assert_eq!(receiver.try_recv().unwrap(), draft(3));
    assert_eq!(receiver.try_recv().unwrap(), translation);
    sender.advance_content_revision();
    sender.send(draft(2)).unwrap();
    assert_eq!(receiver.try_recv().unwrap(), draft(2));
}

#[test]
fn sequential_withdrawals_cannot_resurrect_the_first_queued_draft() {
    let (sender, mut receiver) = provider_event_channel();
    sender
        .send(RealtimeServerEvent::SourceUtteranceDraft {
            utterance_id: 1,
            text: "Synthetic withdrawn first draft.".into(),
            language: None,
        })
        .unwrap();
    for id in [1, 2] {
        sender
            .send(RealtimeServerEvent::SubtitlePreviewWithdrawn {
                source_utterance_id: id,
            })
            .unwrap();
    }
    for id in [1, 2] {
        assert_eq!(
            receiver.try_recv().unwrap(),
            RealtimeServerEvent::SubtitlePreviewWithdrawn {
                source_utterance_id: id
            }
        );
    }
    assert!(receiver.try_recv().is_err());
}

fn identified_preview(id: &str, text: &str) -> RealtimeServerEvent {
    RealtimeServerEvent::SubtitleIdentifiedPreviewPair {
        utterance_id: id.into(),
        source: text.into(),
        translation: format!("Synthetic translation {text}"),
        language: Some("en".into()),
    }
}

fn identified_final(id: &str, text: &str) -> RealtimeServerEvent {
    RealtimeServerEvent::SubtitleIdentifiedFinalPair {
        utterance_id: id.into(),
        source: text.into(),
        translation: format!("Synthetic translation {text}"),
        language: Some("en".into()),
    }
}

#[test]
fn registration_preserves_a_queued_complete_preview_without_a_draft_barrier() {
    let (sender, mut receiver) = provider_event_channel();
    let preview = identified_preview("A", "Synthetic source");
    sender.send(preview.clone()).unwrap();
    let registration = RealtimeServerEvent::UtteranceRegistered {
        utterance_id: "A".into(),
    };
    sender.send(registration.clone()).unwrap();
    assert_eq!(receiver.try_recv().unwrap(), registration);
    assert_eq!(receiver.try_recv().unwrap(), preview);
    assert!(receiver.try_recv().is_err());
}

#[test]
fn registered_newer_complete_preview_survives_a_queued_late_final() {
    let (sender, mut receiver) = provider_event_channel();
    let mut controller = crate::core::lifecycle::session::TranslationSessionController::default();
    for id in ["A", "B"] {
        sender
            .send(RealtimeServerEvent::UtteranceRegistered {
                utterance_id: id.into(),
            })
            .unwrap();
    }
    sender.send(identified_preview("A", "Synthetic A")).unwrap();
    let newer = identified_preview("B", "Synthetic B");
    sender.send(newer.clone()).unwrap();
    sender
        .send(identified_final("A", "Synthetic A final"))
        .unwrap();
    while let Ok(event) = receiver.try_recv() {
        controller.handle(event);
    }
    assert_eq!(controller.state.subtitles.history.len(), 1);
    assert_eq!(
        controller.state.subtitles.history[0].source,
        "Synthetic A final"
    );
    assert_eq!(controller.state.subtitles.source.text, "Synthetic B");
    assert_eq!(
        controller.state.subtitles.translation.text,
        "Synthetic translation Synthetic B"
    );
    assert!(!controller.state.subtitles.source.is_final);
}

#[test]
fn complete_preview_flood_leaves_the_reliable_final_lane_available_and_frozen() {
    let (sender, mut receiver) = provider_event_channel_with_capacity(1);
    for index in 0..1_000 {
        sender
            .send(identified_preview("A", &format!("Synthetic draft {index}")))
            .unwrap();
    }
    let final_event = identified_final("A", "Synthetic final");
    sender.send(final_event.clone()).unwrap();
    assert_eq!(receiver.try_recv().unwrap(), final_event);
    assert!(receiver.try_recv().is_err());
    sender
        .send(identified_preview("A", "Synthetic late draft"))
        .unwrap();
    assert!(receiver.try_recv().is_err());
}

#[test]
fn distinct_registered_sentences_preserve_identical_final_text_without_drafts() {
    let (sender, mut receiver) = provider_event_channel();
    let mut controller = crate::core::lifecycle::session::TranslationSessionController::default();
    for id in ["A", "B"] {
        sender
            .send(RealtimeServerEvent::UtteranceRegistered {
                utterance_id: id.into(),
            })
            .unwrap();
        sender
            .send(identified_final(id, "Synthetic repeated sentence"))
            .unwrap();
    }
    while let Ok(event) = receiver.try_recv() {
        controller.handle(event);
    }
    assert_eq!(controller.state.subtitles.history.len(), 2);
    assert_eq!(
        controller.state.subtitles.source.utterance_id.as_deref(),
        Some("B")
    );
    let expected = controller.state.clone();
    sender
        .send(identified_final("A", "Synthetic repeated sentence"))
        .unwrap();
    controller.handle(receiver.try_recv().unwrap());
    assert_eq!(controller.state, expected);
}

#[test]
fn complete_preview_and_registration_follow_content_revision_admission() {
    let (sender, mut receiver) = provider_event_channel();
    sender
        .send(RealtimeServerEvent::UtteranceRegistered {
            utterance_id: "old".into(),
        })
        .unwrap();
    sender
        .send(identified_preview("old", "Synthetic old"))
        .unwrap();
    sender.advance_content_revision();
    let registration = RealtimeServerEvent::UtteranceRegistered {
        utterance_id: "new".into(),
    };
    let preview = identified_preview("new", "Synthetic new");
    sender.send(registration.clone()).unwrap();
    sender.send(preview.clone()).unwrap();
    assert_eq!(receiver.try_recv().unwrap(), registration);
    assert_eq!(receiver.try_recv().unwrap(), preview);
    assert!(receiver.try_recv().is_err());
}

#[test]
fn finish_drain_uses_the_same_revision_admission_and_keeps_reliable_tail_events() {
    let (sender, mut receiver) = provider_event_channel();
    sender
        .send(RealtimeServerEvent::TranslationFinal("stale".into()))
        .unwrap();
    let revision = sender.advance_content_revision();
    sender
        .send(RealtimeServerEvent::TranslationFinal("current".into()))
        .unwrap();
    sender.send(RealtimeServerEvent::SessionFinished).unwrap();
    let event = receiver.try_recv_with_revision().unwrap();
    assert_eq!(event.content_revision, revision);
    assert_eq!(
        event.event,
        RealtimeServerEvent::TranslationFinal("current".into())
    );
    assert_eq!(
        receiver.try_recv_with_revision().unwrap().event,
        RealtimeServerEvent::SessionFinished
    );
    assert!(receiver.try_recv_with_revision().is_err());
}

#[tokio::test]
async fn admission_preserves_queue_identity_across_reliable_draft_and_content_boundaries() {
    let (sender, mut receiver) = provider_event_channel();
    sender
        .send(RealtimeServerEvent::TranslationStarted)
        .unwrap();
    sender
        .send(RealtimeServerEvent::TranslationDraft(
            "Synthetic draft".into(),
        ))
        .unwrap();
    let reliable = receiver.recv_with_revision().await.unwrap();
    let draft = receiver.recv_with_revision().await.unwrap();
    assert_eq!(reliable.transport_sequence, Some(1));
    assert_eq!(draft.transport_sequence, Some(2));
    assert_eq!(draft.content_revision, 0);
    sender.advance_content_revision();
    sender
        .send(RealtimeServerEvent::TranslationFinal(
            "Synthetic final".into(),
        ))
        .unwrap();
    let next = receiver.recv_with_revision().await.unwrap();
    assert_eq!(next.transport_sequence, Some(3));
    assert_eq!(next.content_revision, 1);
}

#[tokio::test]
async fn generated_overflow_has_no_fabricated_queue_identity() {
    let (sender, mut receiver) = provider_event_channel_with_capacity(1);
    sender
        .send(RealtimeServerEvent::TranslationStarted)
        .unwrap();
    assert_eq!(
        sender.send(RealtimeServerEvent::SessionFinished),
        Err(ProviderEventSendError::Backpressure)
    );
    let overflow = receiver.recv_with_revision().await.unwrap();
    assert_eq!(overflow.transport_sequence, None);
    assert!(matches!(overflow.event, RealtimeServerEvent::Error { .. }));
    assert_eq!(
        receiver
            .recv_with_revision()
            .await
            .unwrap()
            .transport_sequence,
        Some(1)
    );
}

#[tokio::test]
async fn a_previous_identified_final_keeps_the_newer_sentence_draft_but_not_its_own() {
    for draft_id in [7, 8] {
        let (sender, mut receiver) = provider_event_channel();
        let draft = RealtimeServerEvent::SourceUtteranceDraft {
            utterance_id: draft_id,
            text: "Synthetic repeated lyric".into(),
            language: None,
        };
        sender.send(draft.clone()).unwrap();
        let final_event = RealtimeServerEvent::SourceUtteranceFinal {
            utterance_id: 7,
            text: "Synthetic repeated lyric".into(),
            language: None,
        };
        sender.send(final_event.clone()).unwrap();
        assert_eq!(receiver.try_recv().unwrap(), final_event);
        if draft_id == 8 {
            assert_eq!(receiver.try_recv().unwrap(), draft);
        }
        assert!(receiver.try_recv().is_err());
        sender
            .send(RealtimeServerEvent::SourceUtteranceDraft {
                utterance_id: 9,
                text: "Synthetic cleared draft".into(),
                language: None,
            })
            .unwrap();
        sender.advance_content_revision();
        sender.send(RealtimeServerEvent::SessionFinished).unwrap();
        assert_eq!(
            receiver.try_recv().unwrap(),
            RealtimeServerEvent::SessionFinished
        );
        assert!(receiver.try_recv().is_err());
    }
}

#[tokio::test]
async fn an_older_hq_confirmation_and_activity_keep_a_queued_newer_source() {
    let (sender, mut receiver) = provider_event_channel();
    let draft = RealtimeServerEvent::SourceUtteranceDraft {
        utterance_id: 8,
        text: "Synthetic newer source".into(),
        language: None,
    };
    sender.send(draft.clone()).unwrap();
    let confirmed = RealtimeServerEvent::SubtitleConfirmedPair {
        utterance_id: 1,
        source_utterance_id: Some(7),
        source: "Synthetic previous source".into(),
        translation: "Synthetic previous translation".into(),
        language: None,
    };
    for event in [
        confirmed.clone(),
        RealtimeServerEvent::TranslationStarted,
        RealtimeServerEvent::SubtitlePreviewCleared,
    ] {
        sender.send(event.clone()).unwrap();
        assert_eq!(receiver.try_recv().unwrap(), event);
    }
    assert_eq!(receiver.try_recv().unwrap(), draft);
    assert!(receiver.try_recv().is_err());
}

#[tokio::test]
async fn clear_revision_drops_queued_content_but_keeps_lifecycle_and_popped_stamp() {
    let (sender, mut receiver) = provider_event_channel();
    sender
        .send(RealtimeServerEvent::SubtitleFinalPair {
            source: "old".into(),
            language: None,
            translation: "old translation".into(),
        })
        .unwrap();
    let already_popped = receiver.recv_with_revision().await.unwrap();
    sender.send(RealtimeServerEvent::SessionUpdated).unwrap();
    sender
        .send(RealtimeServerEvent::SubtitleFinalPair {
            source: "queued old".into(),
            language: None,
            translation: "old".into(),
        })
        .unwrap();
    sender
        .send(RealtimeServerEvent::SourceDraft {
            text: "old draft".into(),
            language: None,
        })
        .unwrap();
    let revision = sender.advance_content_revision();
    assert!(already_popped.is_content());
    assert_ne!(already_popped.content_revision, revision);
    sender
        .send_content(
            already_popped.content_revision,
            RealtimeServerEvent::TranslationFinal("late old callback".into()),
        )
        .unwrap();
    sender
        .send_content(
            revision,
            RealtimeServerEvent::SourceDraft {
                text: "new".into(),
                language: None,
            },
        )
        .unwrap();
    assert_eq!(
        receiver.recv().await,
        Some(RealtimeServerEvent::SessionUpdated)
    );
    let new = receiver.recv_with_revision().await.unwrap();
    assert_eq!(new.content_revision, revision);
    assert!(matches!(new.event, RealtimeServerEvent::SourceDraft { text, .. } if text == "new"));
    assert!(receiver.try_recv().is_err());
    sender
        .send(RealtimeServerEvent::Error {
            code: "authentication_error".into(),
            message: "fixed".into(),
        })
        .unwrap();
    sender.advance_content_revision();
    assert!(matches!(
        receiver.recv().await,
        Some(RealtimeServerEvent::Error { .. })
    ));
}

#[test]
fn oversized_caption_is_not_retained_and_only_a_fixed_error_reaches_the_receiver() {
    let (sender, mut receiver) = provider_event_channel();
    let oversized = "x".repeat(crate::core::models::MAX_SUBTITLE_TEXT_BYTES + 1);
    for event in [
        RealtimeServerEvent::SourceDraft {
            text: oversized.clone(),
            language: None,
        },
        RealtimeServerEvent::TranslationDraft(oversized.clone()),
        RealtimeServerEvent::SubtitleConfirmedPair {
            source_utterance_id: None,
            utterance_id: 1,
            source: oversized,
            language: None,
            translation: "valid".into(),
        },
    ] {
        assert_eq!(
            sender.send(event),
            Err(ProviderEventSendError::TextTooLarge)
        );
        assert_eq!(
            receiver.try_recv(),
            Ok(RealtimeServerEvent::text_limit_error())
        );
    }
    assert!(sender.inner.source_draft.borrow().is_none());
    assert!(sender.inner.translation_draft.borrow().is_none());
    assert!(receiver.try_recv().is_err());
}

#[test]
fn invalidated_draft_cannot_overtake_a_final_during_publication() {
    let (sender, mut receiver) = provider_event_channel();
    let epoch = AtomicU64::new(1);
    let final_pair = RealtimeServerEvent::SubtitleFinalPair {
        source: "confirmed".into(),
        language: Some("en".into()),
        translation: "已确认".into(),
    };
    let (checked_tx, checked_rx) = std::sync::mpsc::channel();
    let (resume_tx, resume_rx) = std::sync::mpsc::channel();
    let timeout = std::time::Duration::from_secs(5);

    std::thread::scope(|scope| {
        let sender = &sender;
        let epoch = &epoch;
        let final_pair = &final_pair;
        scope.spawn(move || {
            checked_rx.recv_timeout(timeout).unwrap();
            epoch.store(2, Ordering::SeqCst);
            // Force a final into the old check-then-send gap if publication
            // is unlocked. With an atomic check/send it must wait instead.
            let can_publish = sender.inner.dispatch.try_lock().is_ok();
            if can_publish {
                sender.send(final_pair.clone()).unwrap();
                resume_tx.send(()).unwrap();
            } else {
                resume_tx.send(()).unwrap();
                sender.send(final_pair.clone()).unwrap();
            }
        });

        sender
            .send_if(
                RealtimeServerEvent::TranslationDraft("obsolete preview".into()),
                || {
                    let was_current = epoch.load(Ordering::SeqCst) == 1;
                    checked_tx.send(()).unwrap();
                    resume_rx.recv_timeout(timeout).unwrap();
                    was_current
                },
            )
            .unwrap();
    });

    assert_eq!(receiver.try_recv(), Ok(final_pair));
    assert_eq!(receiver.try_recv(), Err(mpsc::error::TryRecvError::Empty));
}

#[test]
fn stale_drafts_are_discarded_without_suppressing_current_drafts() {
    for draft in [
        RealtimeServerEvent::SourceDraft {
            text: "current source".into(),
            language: Some("en".into()),
        },
        RealtimeServerEvent::TranslationDraft("当前译文".into()),
    ] {
        let (sender, mut receiver) = provider_event_channel();
        let epoch = AtomicU64::new(1);
        sender
            .send_if(draft.clone(), || epoch.load(Ordering::SeqCst) == 1)
            .unwrap();
        assert_eq!(receiver.try_recv(), Ok(draft.clone()));

        epoch.store(2, Ordering::SeqCst);
        sender
            .send(RealtimeServerEvent::TranslationStarted)
            .unwrap();
        sender
            .send_if(draft.clone(), || epoch.load(Ordering::SeqCst) == 1)
            .unwrap();
        assert_eq!(
            receiver.try_recv(),
            Ok(RealtimeServerEvent::TranslationStarted)
        );
        assert_eq!(receiver.try_recv(), Err(mpsc::error::TryRecvError::Empty));

        sender
            .send_if(draft.clone(), || epoch.load(Ordering::SeqCst) == 2)
            .unwrap();
        assert_eq!(receiver.try_recv(), Ok(draft));
    }
}

#[tokio::test]
async fn drafts_are_latest_only() {
    let (sender, mut receiver) = provider_event_channel();
    sender
        .send(RealtimeServerEvent::SourceDraft {
            text: "first".into(),
            language: Some("en".into()),
        })
        .unwrap();
    sender
        .send(RealtimeServerEvent::SourceDraft {
            text: "latest".into(),
            language: Some("en".into()),
        })
        .unwrap();

    assert_eq!(
        receiver.recv().await,
        Some(RealtimeServerEvent::SourceDraft {
            text: "latest".into(),
            language: Some("en".into()),
        })
    );
}

#[tokio::test]
async fn interleaved_draft_lanes_are_delivered_in_publish_order() {
    let (sender, mut receiver) = provider_event_channel();
    let translation = RealtimeServerEvent::TranslationDraft("older preview".into());
    let source = RealtimeServerEvent::SourceDraft {
        text: "new source".into(),
        language: Some("en".into()),
    };
    sender.send(translation.clone()).unwrap();
    sender.send(source.clone()).unwrap();

    assert_eq!(receiver.recv().await, Some(translation));
    assert_eq!(receiver.recv().await, Some(source));
}

#[tokio::test]
async fn reliable_events_take_priority_and_suppress_older_drafts() {
    let (sender, mut receiver) = provider_event_channel();
    sender
        .send(RealtimeServerEvent::SourceDraft {
            text: "stale".into(),
            language: Some("en".into()),
        })
        .unwrap();
    let final_pair = RealtimeServerEvent::SubtitleFinalPair {
        source: "confirmed".into(),
        language: Some("en".into()),
        translation: "已确认".into(),
    };
    sender.send(final_pair.clone()).unwrap();

    assert_eq!(receiver.recv().await, Some(final_pair));
    let no_stale =
        tokio::time::timeout(std::time::Duration::from_millis(20), receiver.recv()).await;
    assert!(no_stale.is_err());
}

#[tokio::test]
async fn preview_lifecycle_and_pair_preserve_independent_latest_drafts() {
    for use_async_receive in [false, true] {
        let (sender, mut receiver) = provider_event_channel();
        let started = RealtimeServerEvent::PreviewTranslationStarted { request_id: 1 };
        let translation = RealtimeServerEvent::TranslationDraft("synthetic translation".into());
        let pair = RealtimeServerEvent::SubtitlePreviewPair {
            source_utterance_id: None,
            source: "synthetic source".into(),
            language: Some("en".into()),
            translation: "synthetic translation".into(),
        };
        let finished = RealtimeServerEvent::PreviewTranslationFinished { request_id: 1 };
        let latest_source = RealtimeServerEvent::SourceDraft {
            text: "newer synthetic source".into(),
            language: Some("en".into()),
        };
        sender.send(started.clone()).unwrap();
        sender.send(translation.clone()).unwrap();
        sender.send(pair.clone()).unwrap();
        sender.send(finished.clone()).unwrap();
        sender.send(latest_source.clone()).unwrap();

        // Reliable activity must be observable without swallowing raw
        // recognition or the successful latest-value translation lane.
        for expected in [started, pair, finished, translation, latest_source] {
            let actual = if use_async_receive {
                receiver.recv().await.unwrap()
            } else {
                receiver.try_recv().unwrap()
            };
            assert_eq!(actual, expected);
        }
        assert_eq!(receiver.try_recv(), Err(mpsc::error::TryRecvError::Empty));
    }
}

#[test]
fn final_barrier_remains_ordered_after_preview_signals_and_discards_older_drafts() {
    let (sender, mut receiver) = provider_event_channel();
    let pair = RealtimeServerEvent::SubtitlePreviewPair {
        source_utterance_id: None,
        source: "synthetic source".into(),
        language: Some("en".into()),
        translation: "synthetic preview".into(),
    };
    let finished = RealtimeServerEvent::PreviewTranslationFinished { request_id: 1 };
    let final_pair = RealtimeServerEvent::SubtitleFinalPair {
        source: "corrected synthetic final".into(),
        language: Some("en".into()),
        translation: "synthetic final".into(),
    };
    sender.send(pair.clone()).unwrap();
    sender
        .send(RealtimeServerEvent::TranslationDraft(
            "obsolete draft".into(),
        ))
        .unwrap();
    sender.send(finished.clone()).unwrap();
    sender.send(final_pair.clone()).unwrap();

    assert_eq!(receiver.try_recv(), Ok(pair));
    assert_eq!(receiver.try_recv(), Ok(finished));
    assert_eq!(receiver.try_recv(), Ok(final_pair));
    assert_eq!(receiver.try_recv(), Err(mpsc::error::TryRecvError::Empty));
}

#[tokio::test]
async fn reliable_overflow_emits_one_recoverable_control_event() {
    let (sender, mut receiver) = provider_event_channel_with_capacity(1);
    sender
        .send(RealtimeServerEvent::TranslationStarted)
        .unwrap();
    assert_eq!(
        sender.send(RealtimeServerEvent::SessionFinished),
        Err(ProviderEventSendError::Backpressure)
    );

    assert_eq!(receiver.recv().await, Some(overflow_event()));
    assert_eq!(
        sender.send(RealtimeServerEvent::SessionFinished),
        Err(ProviderEventSendError::Backpressure)
    );
    assert_eq!(
        receiver.recv().await,
        Some(RealtimeServerEvent::TranslationStarted)
    );
}

#[test]
fn overflow_diagnostic_is_content_free() {
    let RealtimeServerEvent::Error { code, message } = overflow_event() else {
        unreachable!();
    };
    assert_eq!(code, OVERFLOW_CODE);
    assert!(!message.contains("subtitle"));
    assert!(!message.contains("translation text"));
}

fn stamped_draft(utterance_id: &str, role: UtteranceRole, text: &str) -> RealtimeServerEvent {
    RealtimeServerEvent::UtteranceText {
        utterance_id: utterance_id.into(),
        role,
        text: text.into(),
        is_final: false,
        language: None,
    }
}

#[test]
fn stamped_drafts_use_the_latest_value_lanes() {
    let (sender, mut receiver) = provider_event_channel();
    // Far more drafts than the reliable lane could hold: an accidental
    // reliable-lane send would fill it and fail with Backpressure.
    for index in 0..200 {
        sender
            .send(stamped_draft(
                &format!("source_{index}"),
                UtteranceRole::Source,
                &format!("source draft {index}"),
            ))
            .unwrap();
        sender
            .send(stamped_draft(
                &format!("source_{index}"),
                UtteranceRole::Translation,
                &format!("译文草稿 {index}"),
            ))
            .unwrap();
    }

    assert_eq!(
        receiver.try_recv(),
        Ok(stamped_draft(
            "source_199",
            UtteranceRole::Source,
            "source draft 199"
        ))
    );
    assert_eq!(
        receiver.try_recv(),
        Ok(stamped_draft(
            "source_199",
            UtteranceRole::Translation,
            "译文草稿 199"
        ))
    );
    assert_eq!(receiver.try_recv(), Err(mpsc::error::TryRecvError::Empty));
}

#[test]
fn stamped_finals_stay_on_the_reliable_lane() {
    let (sender, mut receiver) = provider_event_channel();
    for index in 0..200 {
        sender
            .send(stamped_draft(
                &format!("source_{index}"),
                UtteranceRole::Source,
                &format!("draft {index}"),
            ))
            .unwrap();
    }

    let source_final = RealtimeServerEvent::UtteranceText {
        utterance_id: "source_199".into(),
        role: UtteranceRole::Source,
        text: "final".into(),
        is_final: true,
        language: Some("en".into()),
    };
    let pair = RealtimeServerEvent::SubtitleFinalPair {
        source: "final".into(),
        language: Some("en".into()),
        translation: "定稿".into(),
    };
    sender.send(source_final.clone()).unwrap();
    sender.send(pair.clone()).unwrap();

    assert_eq!(receiver.try_recv(), Ok(source_final));
    assert_eq!(receiver.try_recv(), Ok(pair));
    // The draft published before them cannot resurface after the final.
    assert_eq!(receiver.try_recv(), Err(mpsc::error::TryRecvError::Empty));
}
