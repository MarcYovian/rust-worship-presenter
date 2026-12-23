import { describe, expect, it } from "vitest";
import {
  bibleVersesToScheduleItem,
  createAnnouncementItem,
  extractSectionJumps,
  formatBytes,
  songDetailToScheduleItem,
} from "./defaults";
import type { BibleVerse, SongDetail } from "./types";

describe("defaults & schedule helpers", () => {
  it("converts multi-section SongDetail to ordered SlideEntry list and section jumps", () => {
    const song: SongDetail = {
      id: "song-1",
      title: "Besar Setia-Mu",
      author: "Thomas Chisholm",
      sections: [
        {
          id: "s2",
          sectionType: "chorus",
          label: "Chorus",
          sortOrder: 1,
          slides: ["Besar setia-Mu"],
        },
        {
          id: "s1",
          sectionType: "verse",
          label: "Verse 1",
          sortOrder: 0,
          slides: ["Besar setia-Mu, ya Tuhan", "Tiada bayang perubahan"],
        },
      ],
      createdAt: "2026-12-20T00:00:00Z",
      updatedAt: "2026-12-20T00:00:00Z",
    };

    const item = songDetailToScheduleItem(song, "item-fixed");
    expect(item.id).toBe("item-fixed");
    expect(item.slides).toHaveLength(3);
    expect(item.slides[0].sectionLabel).toBe("Verse 1");
    expect(item.slides[2].sectionLabel).toBe("Chorus");

    const jumps = extractSectionJumps(item.slides);
    expect(jumps).toHaveLength(2);
    expect(jumps[0]).toMatchObject({ label: "Verse 1", firstSlideIndex: 0, slideCount: 2 });
    expect(jumps[1]).toMatchObject({ label: "Chorus", firstSlideIndex: 2, slideCount: 1 });
  });

  it("formats Bible verse range and announcement schedule items accurately", () => {
    const verses: BibleVerse[] = [
      {
        id: 1,
        translation: "TB",
        bookNumber: 43,
        bookName: "Yohanes",
        chapter: 3,
        verse: 16,
        text: "Karena begitu besar kasih Allah...",
        reference: "Yohanes 3:16",
      },
      {
        id: 2,
        translation: "TB",
        bookNumber: 43,
        bookName: "Yohanes",
        chapter: 3,
        verse: 17,
        text: "Sebab Allah mengutus Anak-Nya...",
        reference: "Yohanes 3:17",
      },
    ];

    const bibleItem = bibleVersesToScheduleItem(verses, "bible-1");
    expect(bibleItem.title).toBe("Yohanes 3:16-17");
    expect(bibleItem.slides).toHaveLength(2);
    expect(bibleItem.slides[0].reference).toBe("Yohanes 3:16 (TB)");

    const ann = createAnnouncementItem("Warta Jemaat", ["Slide 1", "  ", "Slide 2"], "ann-1");
    expect(ann.slides).toHaveLength(2);
    expect(ann.slides[1].sectionLabel).toBe("Pengumuman 2");

    expect(formatBytes(512)).toBe("512 B");
    expect(formatBytes(2048)).toBe("2.0 KB");
    expect(formatBytes(3 * 1024 * 1024)).toBe("3.0 MB");
  });
});
