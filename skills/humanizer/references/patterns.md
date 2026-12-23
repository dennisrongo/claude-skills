# AI-writing patterns

The lookup table for [SKILL.md](../SKILL.md), which holds the genre, cluster and no-new-facts rules. Vocabulary lists are in [word-tiers.md](word-tiers.md). Pattern numbers are cited in review output, so keep them stable.

The list follows Wikipedia's "Signs of AI writing", a descriptive field guide for encyclopedia prose. Some signs don't carry over to blogs or engineering docs.

## What not to flag

- Perfect grammar, consistent style, or complex formatting
- Formal or academic vocabulary that is not on the tier lists
- Mixed casual and formal register, or dry prose with no listed tells
- Letter-style greeting or sign-off
- One short emphatic sentence
- "Honestly" or "look" mid-sentence (the tell is the standalone theatrical opener)
- Unsourced claims (most of the web is unsourced)
- Quoted material, titles, proper names, or phrases being discussed rather than used
- An em dash or curly quotes alone (Word and macOS auto-curl)

## What to preserve

- Specific, hard-to-fabricate detail and dated references
- Mixed feelings and unresolved tension
- First person the author already used
- Asides, parentheticals and self-corrections
- Uneven sentence length

---

## Content (1–6)

### 1. Inflated significance, legacy, and broader trends

**Watch for:** stands/serves as, is a testament/reminder, a vital/significant/crucial/pivotal/key role/moment, underscores/highlights its importance, reflects broader, symbolizing its ongoing/enduring/lasting, contributing to the, setting the stage for, marking/shaping the, represents/marks a shift, key turning point, evolving landscape, focal point, indelible mark, deeply rooted

**Before:**
> The Statistical Institute of Catalonia was officially established in 1989, marking a pivotal moment in the evolution of regional statistics in Spain. This initiative was part of a broader movement across Spain to decentralize administrative functions and enhance regional governance.

**After:**
> The Statistical Institute of Catalonia was established in 1989, part of a wider decentralization of administrative functions in Spain.

### 2. Inflated notability and media coverage

**Watch for:** independent coverage, local/regional/national media outlets, written by a leading expert, active social media presence

**Before:**
> Her views have been cited in The New York Times, BBC, Financial Times, and The Hindu. She maintains an active social media presence with over 500,000 followers.

**After:**
> Her views have been cited in The New York Times and the BBC. She has over 500,000 social-media followers.

If the source gives context for one citation (what she said and where), keep that one and drop the rest of the list.

### 3. Superficial "-ing" analysis

Participle phrases tacked on to fake depth.

**Watch for:** highlighting/underscoring/emphasizing..., ensuring..., reflecting/symbolizing..., contributing to..., cultivating/fostering..., encompassing..., showcasing...

**Before:**
> The temple's color palette of blue, green, and gold resonates with the region's natural beauty, symbolizing Texas bluebonnets, the Gulf of Mexico, and the diverse Texan landscapes, reflecting the community's deep connection to the land.

**After:**
> The temple is painted blue, green, and gold, colors meant to evoke Texas bluebonnets and the Gulf of Mexico.

### 4. Promotional language

**Watch for:** boasts a, nestled, in the heart of, natural beauty, breathtaking, must-visit, stunning, renowned, commitment to

**Before:**
> Nestled within the breathtaking region of Gonder in Ethiopia, Alamata Raya Kobo stands as a vibrant town with a rich cultural heritage and stunning natural beauty.

**After:**
> Alamata Raya Kobo is a town in the Gonder region of Ethiopia.

### 5. Vague attributions

**Watch for:** Industry reports, Observers have cited, Experts argue, Some critics argue, several sources/publications (when few are cited)

**Before:**
> Due to its unique characteristics, the Haolai River is of interest to researchers and conservationists. Experts believe it plays a crucial role in the regional ecosystem.

**After:**
> Researchers and conservationists study the Haolai River for its unusual characteristics.

Name a real source if the input has one; otherwise cut the unsupported claim.

### 6. Formulaic "challenges and future prospects" sections

**Watch for:** Despite its... faces several challenges..., Despite these challenges, Challenges and Legacy, Future Outlook

**Before:**
> Despite its industrial prosperity, Korattur faces challenges typical of urban areas, including traffic congestion and water scarcity. Despite these challenges, with its strategic location and ongoing initiatives, Korattur continues to thrive as an integral part of Chennai's growth.

**After:**
> Korattur has traffic congestion and water shortages.

---

## Language and grammar (7–13)

### 7. Overused AI vocabulary

The tell is several words from [word-tiers.md](word-tiers.md) together.

**Before:**
> Additionally, a distinctive feature of Somali cuisine is the incorporation of camel meat. An enduring testament to Italian colonial influence is the widespread adoption of pasta in the local culinary landscape, showcasing how these dishes have integrated into the traditional diet.

**After:**
> Somali cuisine also includes camel meat. Pasta, introduced during Italian colonization, remains common.

### 8. Avoiding "is" and "are"

**Watch for:** serves as/stands as/marks/represents [a], boasts/features/offers [a]

**Before:**
> Gallery 825 serves as LAAA's exhibition space for contemporary art. The gallery features four separate spaces and boasts over 3,000 square feet.

**After:**
> Gallery 825 is LAAA's exhibition space for contemporary art. It has four separate spaces and more than 3,000 square feet.

### 9. Negative parallelisms and tailing negations

"Not only... but...", "It's not just about..., it's...", and clipped negations tacked onto a sentence.

**Before:**
> It's not just about the beat riding under the vocals; it's part of the aggression and atmosphere. It's not merely a song, it's a statement.

**After:**
> The beat under the vocals adds to the aggression and atmosphere.

**Before (tailing negation):**
> The options come from the selected item, no guessing.

**After:**
> The options come from the selected item, so the user doesn't have to guess.

### 10. Rule of three

Ideas forced into threes to look comprehensive.

**Before:**
> The event features keynote sessions, panel discussions, and networking opportunities. Attendees can expect innovation, inspiration, and industry insights.

**After:**
> The event has keynotes and panels, with time for networking.

### 11. Synonym cycling

**Before:**
> The protagonist faces many challenges. The main character must overcome obstacles. The central figure eventually triumphs. The hero returns home.

**After:**
> The protagonist faces many challenges but eventually triumphs and returns home.

### 12. False ranges

"From X to Y" where X and Y are not on a scale.

**Before:**
> Our journey through the universe has taken us from the singularity of the Big Bang to the grand cosmic web, from the birth and death of stars to the enigmatic dance of dark matter.

**After:**
> We have covered the Big Bang, the cosmic web, the birth and death of stars, and dark matter.

### 13. Passive voice and subjectless fragments

The actor is hidden or the subject dropped. Rewrite when active voice is clearer. Pattern 31 covers fragments used for drama.

**Before:**
> No configuration file needed. The results are preserved automatically.

**After:**
> You do not need a configuration file. The system preserves the results automatically.

---

## Style (14–19)

### 14. Em dash overuse

Stacked em dashes, spaced em dashes (` — `) or double hyphens (` -- `) used as sales rhythm. Replace them with a period, comma, colon or parentheses. A writing sample that uses them outranks this; match its frequency.

**Before:**
> The term is primarily promoted by Dutch institutions—not by the people themselves. You don't say "Netherlands, Europe" as an address—yet this mislabeling continues—even in official documents.

**After:**
> The term is primarily promoted by Dutch institutions, not by the people themselves. You don't say "Netherlands, Europe" as an address, yet this mislabeling continues in official documents.

### 15. Mechanical boldface

**Before:**
> It blends **OKRs (Objectives and Key Results)**, **KPIs (Key Performance Indicators)**, and visual strategy tools such as the **Business Model Canvas (BMC)** and **Balanced Scorecard (BSC)**.

**After:**
> It blends OKRs, KPIs, and visual strategy tools like the Business Model Canvas and Balanced Scorecard.

### 16. Inline-header lists

List items that open with a bold header and a colon.

**Before:**
> - **User Experience:** The user experience has been significantly improved with a new interface.
> - **Performance:** Performance has been enhanced through optimized algorithms.
> - **Security:** Security has been strengthened with end-to-end encryption.

**After:**
> The update has a new interface and faster algorithms, and adds end-to-end encryption.

### 17. Title case in headings

**Before:** `## Strategic Negotiations And Global Partnerships`

**After:** `## Strategic negotiations and global partnerships`

### 18. Decorative emoji

**Before:**
> 🚀 **Launch Phase:** The product launches in Q3
> 💡 **Key Insight:** Users prefer simplicity
> ✅ **Next Steps:** Schedule follow-up meeting

**After:**
> The product launches in Q3. Users prefer simplicity. Next step: schedule a follow-up meeting.

### 19. Curly quotation marks

A tell only when stacked with other patterns.

**Before:** He said “the project is on track” but others disagreed.

**After:** He said "the project is on track" but others disagreed.

---

## Communication (20–22)

### 20. Chatbot leftovers

**Watch for:** I hope this helps, Of course!, Certainly!, You're absolutely right!, Would you like..., Want me to...?, let me know, here is a...

**Before:**
> Here is an overview of the French Revolution. It began in 1789 amid a financial crisis and food shortages. I hope this helps! Let me know if you'd like me to expand on any section.

**After:**
> The French Revolution began in 1789 amid a financial crisis and food shortages.

### 21. Cutoff disclaimers and speculative gap-filling

A disclaimer about incomplete information left in the text, or a paragraph about not finding a source followed by plausible filler. Say what isn't known, or cut the sentence.

**Watch for:** as of [date], Up to my last training update, While specific details are limited/scarce..., based on available information, not publicly available, maintains a low profile, keeps personal details private, prefers to stay out of the spotlight, likely [grew up/studied/began], it is believed that

**Before:**
> Information about her early life is not publicly available, suggesting she maintains a low profile and keeps personal details private. She likely grew up in a middle-class household, which shaped her later interest in education reform.

**After:**
> Her early life is not documented in the available sources.

### 22. Sycophantic tone

**Before:**
> Great question! You're absolutely right that this is a complex topic. That's an excellent point about the economic factors.

**After:**
> The economic factors you mentioned are relevant here.

---

## Filler and hedging (23–29)

### 23. Filler phrases

- "In order to achieve this goal" → "To achieve this"
- "Due to the fact that it was raining" → "Because it was raining"
- "At this point in time" → "Now"
- "In the event that you need help" → "If you need help"
- "The system has the ability to process" → "The system can process"
- "It is important to note that the data shows" → "The data shows"

### 24. Excessive hedging

**Before:**
> It could potentially possibly be argued that the policy might have some effect on outcomes.

**After:**
> The policy may affect outcomes.

### 25. Generic positive conclusions

**Before:**
> The future looks bright for the company. Exciting times lie ahead as they continue their journey toward excellence. This represents a major step in the right direction.

**After:** cut the paragraph and end on the last concrete fact, or on real plans if the source states them.

### 26. Hyphenated compounds

**Watch for:** third-party, cross-functional, client-facing, data-driven, decision-making, well-known, high-quality, real-time, long-term, end-to-end

AI hyphenates these everywhere, including after the noun. Keep the hyphen before the noun (`a high-quality report`), where it is correct English, and drop it after (`the report is high quality`).

**Before:**
> The cross-functional team delivered a high-quality, data-driven report. The team is cross-functional, the report is high-quality, and the methodology is data-driven.

**After:**
> The cross-functional team delivered a high-quality, data-driven report. The team is cross functional, the report is high quality, and the methodology is data driven.

### 27. Persuasive authority tropes

Ceremony that pretends to cut through noise, then restates an ordinary point.

**Watch for:** The real question is, at its core, in reality, what really matters, fundamentally, the deeper issue, the heart of the matter

**Before:**
> The real question is whether teams can adapt. At its core, what really matters is organizational readiness.

**After:**
> The question is whether teams can adapt. That depends on organizational readiness.

### 28. Signposting

**Watch for:** Let's dive in, let's explore, let's break this down, here's what you need to know, now let's look at, without further ado, In this section we'll..., ...as we've seen

**Before:**
> Let's dive into how caching works in Next.js. Here's what you need to know. Next.js caches data at request memoization, the data cache, and the router cache.

**After:**
> Next.js caches data at request memoization, the data cache, and the router cache.

### 29. Warm-up line under a heading

**Before:**
> ## Performance
>
> Speed matters.
>
> When users hit a slow page, they leave.

**After:**
> ## Performance
>
> When users hit a slow page, they leave.

---

## Rhetoric (30–36)

### 30. Forced metaphors

Strained or mixed imagery, or a metaphor explained right after it is used. Say the literal thing.

**Before:**
> The codebase is a garden we must tend, pruning dead branches and planting seeds of innovation so the whole ecosystem can flourish. In other words, delete unused code and add features.

**After:**
> Delete unused code and add features.

### 31. Dramatic fragments and punchy kickers

Two- or three-word sentences for drama, staccato "X. And Y. And Z." runs, a quotable line closing every paragraph. One short sentence for emphasis is fine; a run of them is engineered.

**Before:**
> The catalog, honestly priced. Pay for what it does. Not promises. It just works. Every time.

**After:**
> The catalog is priced for what it does, not for promises.

### 32. Rhetorical questions answered immediately

**Watch for:** "What if...?", "The question is...", "Ever wondered...?", "Think about it."

Keep a question only if the source had it and doesn't answer it in the next sentence.

**Before:**
> What makes an API good? It comes down to predictability. Think about it: developers want to know exactly what they will get back.

**After:**
> A good API is predictable, so developers know exactly what they will get back.

### 33. Sentence-opener tics

**Watch for:** So..., Look,, a standalone Honestly?, stacked sentence-initial And/But, "I think"/"I believe" before a fact, adverb openers (Interestingly, Importantly, Notably, Crucially, Essentially, Ultimately)

One And/But is not a tell.

**Before:**
> So, the results were mixed. Interestingly, adoption went up. Importantly, churn went up too. I think that means the feature still needs work.

**After:**
> The results were mixed: adoption rose, but churn rose alongside it, so the feature still needs work.

### 34. Reassurance kickers

**Watch for:** And that's okay., And that's fine., There's nothing wrong with that., no shame in..., you're not alone, it's completely normal

**Before:**
> You might not have a testing setup yet. And that's okay. Plenty of teams start without one, and there's nothing wrong with that.

**After:**
> Many teams start without a testing setup.

### 35. Diff-anchored writing

Documentation or comments that narrate a change instead of describing the thing as it is. Fine in a changelog, release note or migration guide.

**Before:**
> This function was added to replace the previous approach of iterating through all items, which caused O(n²) performance.

**After:**
> This function avoids iterating through all items, which would be O(n²).

### 36. Aphorism formulas

**Watch for:** X is the Y of Z, X becomes a trap, X is not a tool but a mirror, the language of, the currency of, the architecture of

**Before:**
> Symmetry is the language of trust. Efficiency becomes a trap when teams forget the human layer.

**After:**
> Symmetry often reads as trust. Efficiency becomes a problem when teams forget the people in the system.
