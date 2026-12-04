# Advent of Code 2026

Back at it, 8 years after my first, short-lived attempt. I'm using this opportunity to learn Rust, so pardon the messiness.

## Thoughts

Beware: potential spoilers!

<details>
  <summary>Problem 01</summary>
  
  Troubles with Rust aside (couldn't write to a hashmap while iterating through it, so I had to change my approach), I tried my best to keep big-O complexity low. The resulting solution is a bit harder to read than if I sticked to vector sorting, but (supposedly) more performant. Does it matter? Probably not. It was fun, though.
</details>

<details>
  <summary>Problem 02</summary>
  
  I had read spoilers about this one: "I saw the missing letter coming from a mile away", they said. I didn't understand what they meant until I got to the second part. That's because computing the max distance would be trivial if we assumed we had at least one stop of each kind--big assumption!
  
  Rust-wise, moving between `String`, `str`, and `&str` is still a bit nebulous to me. At the same time, iterators are super fun! WDYM I can just `iter::repeat` a value and `take(n)`? What an elegant standard library.
</details>

<details>
  <summary>Problem 03</summary>
  
  Encountered quite a few issues with borrows and whatnot, again. I set out to use a `Vec<Vec<T>>` (which I know it's inefficient, but whatever) but couldn't get it to work. I guess I still can't get memory to do my bidding.

  Regarding the problem itself, in the second part, it really stress-tested my overall approach. Execution takes around 30 seconds on my machine--even with a few optimizations in place. I wanted to consume input as I read it, without loading it all into memory, but maybe it backfired a little. Classic issue of memory vs speed, I guess.
</details>