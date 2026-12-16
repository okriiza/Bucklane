use tauri::{AppHandle, State};
use tauri_specta::Event;

use crate::app_state::AppState;
use crate::domain::compare::{CompareInput, CompareResult, EnqueueCompareCopyInput};
use crate::domain::transfer::EnqueueItemResult;
use crate::errors::AppError;
use crate::events::CompareProgress;

/// Lists both locations and reports what the source has, in the date range,
/// that the destination doesn't. Changes nothing. Progress arrives as
/// `compare-progress` events.
#[tauri::command]
#[specta::specta]
pub async fn compare_locations(
    app: AppHandle,
    state: State<'_, AppState>,
    input: CompareInput,
) -> Result<CompareResult, AppError> {
    let comparison_id = input.comparison_id.clone();
    state
        .compare()?
        .compare(input, |source_objects, destination_objects| {
            let _ = CompareProgress {
                comparison_id: comparison_id.clone(),
                source_objects,
                destination_objects,
            }
            .emit(&app);
        })
        .await
}

#[tauri::command]
#[specta::specta]
pub fn cancel_comparison(state: State<'_, AppState>, comparison_id: String) {
    state.comparisons.cancel(&comparison_id);
}

/// Queues copies of differences to the same relative keys at the destination.
#[tauri::command]
#[specta::specta]
pub async fn enqueue_compare_copy(
    state: State<'_, AppState>,
    input: EnqueueCompareCopyInput,
) -> Result<Vec<EnqueueItemResult>, AppError> {
    state.transfers()?.enqueue_compare_copy(input).await
}
