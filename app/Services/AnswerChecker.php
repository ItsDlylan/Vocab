<?php

namespace App\Services;

use App\Models\Review;
use App\Models\Term;
use Illuminate\Support\Str;

/** Decides whether a typed answer names the term. */
class AnswerChecker
{
    /** Longer answers are descriptions, not names. */
    private const MAX_WORDS = 6;

    public function check(Term $term, string $answer): string
    {
        return match (true) {
            $this->names($answer, [$term->term, ...$term->accept ?? []]) => Review::CORRECT,
            $this->names($answer, $term->also ?? []) => Review::ALTERNATIVE,
            default => Review::MISS,
        };
    }

    /** @param  list<string>  $forms */
    public function names(string $answer, array $forms): bool
    {
        $said = $this->plain($answer);
        if ($said === '' || str_word_count($said, 0, '0..9') > self::MAX_WORDS) {
            return false;
        }

        foreach ($forms as $form) {
            $form = $this->plain($form);
            // "use a trim sheet" names it; so does "trimsheet" or a small slip.
            if (str_contains(" $said ", " $form ") || $this->close(str_replace(' ', '', $said), str_replace(' ', '', $form))) {
                return true;
            }
        }

        return false;
    }

    private function close(string $said, string $form): bool
    {
        $slips = match (true) {
            strlen($form) < 5 => 0,
            strlen($form) < 9 => 1,
            default => 2,
        };

        return $said === $form || $said === $form.'s' || levenshtein(substr($said, 0, 255), $form) <= $slips;
    }

    private function plain(string $text): string
    {
        return trim(preg_replace('/[^a-z0-9]+/', ' ', Str::lower(Str::ascii($text))));
    }
}
