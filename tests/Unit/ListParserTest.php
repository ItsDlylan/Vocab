<?php

namespace Tests\Unit;

use App\Services\ListParser;
use PHPUnit\Framework\TestCase;

class ListParserTest extends TestCase
{
    public function test_it_reads_a_grok_list(): void
    {
        $list = (new ListParser)->parse(file_get_contents(__DIR__.'/../Fixtures/grok-list.md'));

        $this->assertSame('Video Editing & Production', $list['topic']);
        $this->assertSame(['Three-point edit', 'Ducking', 'Fast start'], array_column($list['terms'], 'term'));
        $this->assertSame(['Editorial & Rhythm', 'Audio & Delivery', 'Audio & Delivery'], array_column($list['terms'], 'category'));

        $last = $list['terms'][2];
        $this->assertStringContainsString('(the `moov` atom)', $last['definition']);
        $this->assertSame('Export the MP4 with `-movflags +faststart` so Shorts and web players can start playback immediately.', $last['prompt']);
        $this->assertSame('FFmpeg Formats Documentation', $last['source_title']);
        $this->assertSame('https://ffmpeg.org/ffmpeg-formats.html', $last['source_url']);
    }

    public function test_it_finds_nothing_in_ordinary_text(): void
    {
        $this->assertSame([], (new ListParser)->parse("Just a note.\n\nWith two lines.")['terms']);
    }
}
