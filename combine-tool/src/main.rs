// Copyright 2026 Connor Horman
//
// Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the “Software”),
// to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense,
// and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED,
// INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
// IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
// WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

// Note: This is an incredibly hacky way of doing this and is designated as temporary. Therefore you can expect this to still be in use in the year 2036 or when it breaks, whichever comes first.
// This is not an acceptable way to combine svg files, it was just fast to write.

use std::{ffi::OsStr, io::Write};

fn main() -> std::io::Result<()> {
    for consonant in std::fs::read_dir("consonants")? {
        let consonant = consonant?.path();

        if consonant.extension() != Some(OsStr::new("svg")) {
            continue;
        }

        let cname = consonant.file_stem().and_then(OsStr::to_str).unwrap();

        let cfile = std::fs::read_to_string(&consonant)?;

        let (preamble, rest) = cfile.split_once("<defs/>").unwrap();

        let preamble = preamble.trim();

        let (cimportant_part, _) = rest.split_once("</svg").unwrap();

        let cimportant_part = cimportant_part.trim();

        for vowel in std::fs::read_dir("vowels")? {
            let vowel = vowel?.path();
            if vowel.extension() != Some(OsStr::new("svg")) {
                continue;
            }

            let vname = vowel.file_stem().and_then(OsStr::to_str).unwrap();

            let vfile = std::fs::read_to_string(&vowel)?;

            let (_, rest) = vfile.split_once("<defs/>").unwrap();

            let (vimportant_part, _) = rest.split_once("</svg").unwrap();

            let vimportant_part = vimportant_part.trim();

            let mut file = std::fs::File::create(format!("combined/{cname}{vname}.svg"))?;

            writeln!(file, "{preamble}")?;
            writeln!(file, "    <defs/>")?;
            writeln!(file, "    {cimportant_part}")?;
            writeln!(file, "    {vimportant_part}")?;
            writeln!(file, "</svg>")?;
        }
    }

    Ok(())
}
