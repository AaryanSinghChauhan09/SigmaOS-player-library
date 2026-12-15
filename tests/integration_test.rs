// SPDX-License-Identifier: GPL-3.0-or-later
//! Integration tests for sigmaos-player-library (AAA pattern).

use sigmaos_player_library::{LibraryError, MediaLibrary, MediaTrack, Playlist};

fn track(id: &str, title: &str, artist: &str, secs: u32) -> MediaTrack {
    MediaTrack::new(id, title, artist, format!("/music/{id}.flac"), secs).unwrap()
}

#[test]
fn track_title_is_trimmed() {
    // Arrange & Act
    let t = MediaTrack::new("t1", "  Padded Title  ", "Artist", "/m/t.flac", 100).unwrap();

    // Assert
    assert_eq!(t.title, "Padded Title");
}

#[test]
fn track_builder_sets_album_genre_and_keeps_defaults() {
    // Arrange & Act
    let t = track("t1", "Song", "Artist", 60)
        .with_album("Greatest Hits")
        .with_genre("Synthwave");

    // Assert
    assert_eq!(t.album, "Greatest Hits");
    assert_eq!(t.genre, "Synthwave");
    assert_eq!(t.play_count, 0);
}

#[test]
fn search_is_case_insensitive_across_fields() {
    // Arrange
    let mut lib = MediaLibrary::new();
    lib.add_track(track("t1", "Neon Skyline", "Kavinsky", 218))
        .unwrap();
    lib.add_track(track("t2", "Nightcall", "Kavinsky", 258))
        .unwrap();

    // Act
    let by_artist = lib.search("KAVINSKY");
    let by_title = lib.search("neon");
    let none = lib.search("zzzz");

    // Assert
    assert_eq!(by_artist.len(), 2);
    assert_eq!(by_title.len(), 1);
    assert!(by_title[0].id == "t1");
    assert!(none.is_empty());
}

#[test]
fn search_matches_album_and_genre() {
    // Arrange
    let mut lib = MediaLibrary::new();
    lib.add_track(
        track("t1", "A", "B", 60)
            .with_album("Discovery")
            .with_genre("Electronic"),
    )
    .unwrap();

    // Act & Assert
    assert_eq!(lib.search("discovery").len(), 1);
    assert_eq!(lib.search("electronic").len(), 1);
}

#[test]
fn record_play_increments_counter_and_returns_new_count() {
    // Arrange
    let mut lib = MediaLibrary::new();
    lib.add_track(track("t1", "Song", "Artist", 60)).unwrap();

    // Act
    let c1 = lib.record_play("t1").unwrap();
    let c2 = lib.record_play("t1").unwrap();

    // Assert
    assert_eq!((c1, c2), (1, 2));
    assert_eq!(lib.get_track("t1").unwrap().play_count, 2);
}

#[test]
fn record_play_unknown_track_is_track_not_found() {
    // Arrange
    let mut lib = MediaLibrary::new();

    // Act
    let err = lib.record_play("ghost").unwrap_err();

    // Assert
    assert_eq!(err, LibraryError::TrackNotFound("ghost".into()));
}

#[test]
fn playlist_remove_track_returns_membership() {
    // Arrange
    let mut pl = Playlist::new("mix");
    pl.add_track("a");
    pl.add_track("b");

    // Act & Assert
    assert!(pl.remove_track("a"));
    assert!(!pl.remove_track("a")); // already removed
    assert_eq!(pl.track_ids, vec!["b".to_string()]);
}

#[test]
fn create_playlist_is_idempotent_by_name() {
    // Arrange
    let mut lib = MediaLibrary::new();

    // Act
    lib.create_playlist("fav").add_track("t1");
    lib.create_playlist("fav").add_track("t2");

    // Assert: same playlist accumulated both tracks
    assert_eq!(lib.get_playlist("fav").unwrap().track_ids.len(), 2);
}

#[test]
fn get_playlist_unknown_is_playlist_not_found() {
    // Arrange
    let lib = MediaLibrary::new();

    // Act
    let err = lib.get_playlist("nope").unwrap_err();

    // Assert
    assert_eq!(err, LibraryError::PlaylistNotFound("nope".into()));
}

#[test]
fn total_duration_sums_all_tracks() {
    // Arrange
    let mut lib = MediaLibrary::new();
    lib.add_track(track("a", "A", "X", 100)).unwrap();
    lib.add_track(track("b", "B", "Y", 200)).unwrap();

    // Act & Assert
    assert_eq!(lib.total_duration(), 300);
}

#[test]
fn playlist_may_reference_missing_tracks_leniently() {
    // Arrange: playlists don't validate track existence on add
    let mut lib = MediaLibrary::new();
    lib.create_playlist("draft").add_track("not-yet-added");

    // Act & Assert
    assert_eq!(
        lib.get_playlist("draft").unwrap().track_ids,
        vec!["not-yet-added".to_string()]
    );
}
