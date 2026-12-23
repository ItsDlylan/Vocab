<?php

namespace App\Rules;

use Closure;
use DOMDocument;
use Illuminate\Contracts\Validation\ValidationRule;

/** A small, well-formed SVG that a browser can show in an <img> tag, where scripts and outside files are switched off. */
class Drawing implements ValidationRule
{
    public function validate(string $attribute, mixed $value, Closure $fail): void
    {
        if (! is_string($value) || strlen($value) > 40000) {
            $fail('The :attribute must be SVG text under 40,000 characters.');

            return;
        }

        $before = libxml_use_internal_errors(true);
        $document = new DOMDocument;
        $loaded = stripos($value, '<!DOCTYPE') === false && trim($value) !== '' && $document->loadXML($value, LIBXML_NONET);
        libxml_clear_errors();
        libxml_use_internal_errors($before);

        $root = $loaded ? $document->documentElement : null;
        if ($root?->localName !== 'svg' || $root->namespaceURI !== 'http://www.w3.org/2000/svg' || ! $root->hasAttribute('viewBox')) {
            $fail('The :attribute must be one well-formed <svg xmlns="http://www.w3.org/2000/svg"> element with a viewBox and no doctype.');
        }
    }
}
