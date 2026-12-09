import type { Track } from '../types'
import { folderLabel } from './format'

/** Album / artist aggregation used by the browse views. Pure functions only. */

export const UNKNOWN_ALBUM = '未知专辑'
export const UNKNOWN_ARTIST = '未知艺术家'

export type AlbumSort = 'title' | 'artist' | 'year' | 'added'
export type ArtistSort = 'name' | 'albums' | 'tracks'

export interface Album {
  key: string
  title: string
  albumArtist: string
  year: number | null
  genre: string | null
  coverTrack: Track
  tracks: Track[]
  folders: string[]
  discCount: number
  totalDuration: number
  /** Newest file mtime in the album, used by the "recently added" sort. */
  addedAt: number
  unknown: boolean
}

export interface Artist {
  name: string
  albums: Album[]
  tracks: Track[]
  coverTrack: Track
  albumCount: number
  trackCount: number
  totalDuration: number
}

function albumTitle(track: Track): string {
  return (track.album ?? '').trim() || UNKNOWN_ALBUM
}

/** `album + '|' + (albumArtist || artist)`；同名专辑不同艺术家不会合并。 */
export function albumKey(track: Track): string {
  const album = (track.album ?? '').trim()
  // 没有专辑名的曲目按文件夹聚合，避免整库未知曲目挤成一张巨型专辑。
  if (!album) return `#folder|${track.folder}`
  const artist = (track.albumArtist ?? '').trim() || (track.artist ?? '').trim()
  return `${album}|${artist}`
}

export function albumArtistName(track: Track): string {
  return (track.albumArtist ?? '').trim() || (track.artist ?? '').trim() || UNKNOWN_ARTIST
}

export function artistName(track: Track): string {
  return (track.artist ?? '').trim() || UNKNOWN_ARTIST
}

/** 专辑内曲目口径：碟号 → 音轨号 → 标题。 */
export function compareTracksForAlbum(a: Track, b: Track): number {
  const discA = a.discNo && a.discNo > 0 ? a.discNo : 1
  const discB = b.discNo && b.discNo > 0 ? b.discNo : 1
  if (discA !== discB) return discA - discB
  const trackA = a.trackNo && a.trackNo > 0 ? a.trackNo : Number.MAX_SAFE_INTEGER
  const trackB = b.trackNo && b.trackNo > 0 ? b.trackNo : Number.MAX_SAFE_INTEGER
  if (trackA !== trackB) return trackA - trackB
  return a.title.localeCompare(b.title, 'zh-Hans-CN')
}

/** 选一张封面：优先非 CUE 虚拟曲目（同一镜像的封面都一样，实体文件读取更直接）。 */
function pickCoverTrack(tracks: Track[]): Track {
  return tracks.find((track) => !track.cue) ?? tracks[0]
}

export function buildAlbums(tracks: Track[]): Album[] {
  const map = new Map<string, Album>()
  for (const track of tracks) {
    const key = albumKey(track)
    let album = map.get(key)
    if (!album) {
      album = {
        key,
        title: albumTitle(track),
        albumArtist: albumArtistName(track),
        year: null,
        genre: null,
        coverTrack: track,
        tracks: [],
        folders: [],
        discCount: 1,
        totalDuration: 0,
        addedAt: 0,
        unknown: !(track.album ?? '').trim(),
      }
      map.set(key, album)
    }
    album.tracks.push(track)
    if (!album.folders.includes(track.folder)) album.folders.push(track.folder)
    if (track.year && (!album.year || track.year < album.year)) album.year = track.year
    if (!album.genre && track.genre) album.genre = track.genre
    album.totalDuration += track.duration || 0
    album.addedAt = Math.max(album.addedAt, track.modified || 0)
    const disc = track.discNo && track.discNo > 0 ? track.discNo : 1
    if (disc > album.discCount) album.discCount = disc
  }

  const albums = [...map.values()]
  for (const album of albums) {
    album.tracks.sort(compareTracksForAlbum)
    album.coverTrack = pickCoverTrack(album.tracks)
  }
  return albums
}

export function sortAlbums(albums: Album[], sort: AlbumSort): Album[] {
  const sorted = [...albums]
  sorted.sort((a, b) => {
    switch (sort) {
      case 'artist': {
        const byArtist = a.albumArtist.localeCompare(b.albumArtist, 'zh-Hans-CN')
        if (byArtist !== 0) return byArtist
        return a.title.localeCompare(b.title, 'zh-Hans-CN')
      }
      case 'year': {
        // 新专辑在前；没有年份的放最后。
        if (a.year == null && b.year == null) return 0
        if (a.year == null) return 1
        if (b.year == null) return -1
        return b.year - a.year
      }
      case 'added':
        return b.addedAt - a.addedAt
      case 'title':
      default: {
        // 未知专辑永远排在最后。
        if (a.unknown !== b.unknown) return a.unknown ? 1 : -1
        return a.title.localeCompare(b.title, 'zh-Hans-CN')
      }
    }
  })
  return sorted
}

export function filterAlbums(albums: Album[], query: string): Album[] {
  const needle = query.trim().toLowerCase()
  if (!needle) return albums
  return albums.filter((album) => {
    if (album.title.toLowerCase().includes(needle)) return true
    if (album.albumArtist.toLowerCase().includes(needle)) return true
    if (album.folders.some((folder) => folderLabel(folder).toLowerCase().includes(needle))) {
      return true
    }
    return album.tracks.some((track) => artistName(track).toLowerCase().includes(needle))
  })
}

/** 未知专辑的副标题：文件夹名。 */
export function albumFolderLabel(album: Album): string {
  return album.folders.length > 0 ? folderLabel(album.folders[0]) : ''
}

export function buildArtists(tracks: Track[], albums?: Album[]): Artist[] {
  const albumList = albums ?? buildAlbums(tracks)
  const map = new Map<string, Artist>()

  const ensure = (name: string, sample: Track): Artist => {
    let artist = map.get(name)
    if (!artist) {
      artist = {
        name,
        albums: [],
        tracks: [],
        coverTrack: sample,
        albumCount: 0,
        trackCount: 0,
        totalDuration: 0,
      }
      map.set(name, artist)
    }
    return artist
  }

  for (const track of tracks) ensure(artistName(track), track).tracks.push(track)

  for (const album of albumList) {
    const names = new Set(album.tracks.map(artistName))
    for (const name of names) ensure(name, album.coverTrack).albums.push(album)
  }

  const artists = [...map.values()]
  for (const artist of artists) {
    artist.tracks.sort(compareTracksForAlbum)
    artist.albums.sort((a, b) => (b.year ?? 0) - (a.year ?? 0) || a.title.localeCompare(b.title, 'zh-Hans-CN'))
    artist.albumCount = artist.albums.length
    artist.trackCount = artist.tracks.length
    artist.totalDuration = artist.tracks.reduce((sum, track) => sum + (track.duration || 0), 0)
    artist.coverTrack = artist.albums[0]?.coverTrack ?? pickCoverTrack(artist.tracks)
  }
  return artists
}

export function sortArtists(artists: Artist[], sort: ArtistSort): Artist[] {
  const sorted = [...artists]
  sorted.sort((a, b) => {
    if (sort === 'albums') return b.albumCount - a.albumCount || a.name.localeCompare(b.name)
    if (sort === 'tracks') return b.trackCount - a.trackCount || a.name.localeCompare(b.name)
    return a.name.localeCompare(b.name, 'zh-Hans-CN')
  })
  return sorted
}

export function filterArtists(artists: Artist[], query: string): Artist[] {
  const needle = query.trim().toLowerCase()
  if (!needle) return artists
  return artists.filter((artist) => artist.name.toLowerCase().includes(needle))
}
