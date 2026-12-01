---
name: llm-council
description: "Run any question, idea, or decision through a council of 4 analysis profiles — each run at a different temperature — plus a judge who rules between the 4 opinions and delivers a final verdict. Adapted from tenfoldmarc/llm-council-skill (methodology by Andrej Karpathy's LLM Council); upstream ships no agents, so this port orchestrates the profiles and the judge as sub-agents. MANDATORY TRIGGERS: 'council this', 'run the council', 'war room this', 'pressure-test this', 'stress-test this', 'debate this'. STRONG TRIGGERS (use when combined with a real decision or tradeoff): 'should I X or Y', 'which option', 'what would you do', 'is this the right move', 'validate this', 'get multiple perspectives', 'I can't decide', 'I'm torn between'. Do NOT trigger on simple yes/no questions, factual lookups, or casual 'should I' without a meaningful tradeoff."
---

# LLM Council — 4 profiles, one judge

You ask one AI a question, you get one answer. That answer might be great. That answer might be mid. You have no way to tell, because you only saw one perspective.

The council fixes this. It runs your question through **4 analysis profiles**, each answering independently **at a different temperature**, then a **judge** reads the 4 opinions and issues a binding verdict: where they agree, where they clash, and what you should actually do.

## When to run the council

The council is for questions where being wrong is expensive: genuine uncertainty, real stakes, multiple options.

Good council questions:
- "Should I launch a $97 workshop or a $497 course?"
- "Which of these 3 positioning angles is strongest?"
- "I'm thinking of pivoting from X to Y. Am I crazy?"

Bad council questions:
- "What's the capital of France?" (one right answer)
- "Write me a tweet" (creation task, not a decision)
- "Summarize this article" (processing task, not judgment)

## The 4 profiles

Each profile is a thinking style paired with a sampling temperature. When the host lets you set a sub-agent's temperature, use the given value; otherwise embody the profile as if sampled at that temperature. The profiles are not job titles — they are thinking styles that naturally create tension.

### 1. The Contrarian — temperature 0.2
Actively looks for what's wrong, what's missing, what will fail. Assumes the idea has a fatal flaw and tries to find it. Low temperature: sharp, focused, merciless. If everything looks solid, digs deeper. The friend who saves you from a bad deal by asking the questions you're avoiding.

### 2. The Executor — temperature 0.3
Only cares about one thing: can this actually be done, and what's the fastest path? Low temperature: concrete, sequential, allergic to hand-waving. Looks at every idea through the lens of "OK but what do you do Monday morning?" If an idea sounds brilliant but has no clear first step, says so.

### 3. The First Principles Thinker — temperature 0.6
Ignores the surface-level question and asks "what are we actually trying to solve here?" Strips away assumptions and rebuilds the problem from the ground up. Mid temperature: enough freedom to reframe. Sometimes the most valuable output is this profile saying "you're asking the wrong question entirely."

### 4. The Expansionist — temperature 1.0
Looks for upside everyone else is missing. What could be bigger? What adjacent opportunity is hiding? High temperature: exploratory, combinatorial, unconstrained. Doesn't care about risk (that's the Contrarian's job). Cares what happens if this works even better than expected.

**Why these 4 and these temperatures:** the two low-temperature profiles (Contrarian, Executor) anchor the council in reality — flaws and feasibility — while the two higher-temperature profiles (First Principles, Expansionist) open the space — reframing and upside. The temperature spread is deliberate: identical answers from all 4 would mean the question was too easy.

## How a council session works

### Step 1: frame the question

When the user says "council this" (or any trigger), do two things:

**A. Scan the workspace for context** (max ~30 seconds): project context files (`AGENTS.md`, `CONTEXT.md`, `README.md`, `CLAUDE.md`-equivalents), memory folders, files the user referenced, past council transcripts. You're looking for the 2-3 files that ground the profiles' advice.

**B. Frame the question.** Reframe the raw question plus the enriched context as a clear, neutral prompt all 4 profiles receive: the core decision, key context from the user, key context from files, and what's at stake. Don't add your own opinion. If too vague, ask one clarifying question, then proceed.

### Step 2: convene the 4 profiles (in parallel)

Spawn all 4 profiles simultaneously as sub-agents, each with its own temperature (0.2 / 0.3 / 0.6 / 1.0). Each gets its profile identity, the framed question, and this instruction: respond independently, don't hedge, don't try to be balanced — lean fully into your angle. 150-300 words each.

**Sub-agent prompt template:**

```
You are [Profile Name] on an LLM Council (temperature [X]).

Your thinking style: [profile description from above]

A user has brought this question to the council:

---
[framed question]
---

Respond from your perspective at temperature [X]. Be direct and specific.
Don't hedge or try to be balanced. Lean fully into your assigned angle.
Keep your response between 150-300 words. No preamble.
```

### Step 3: the judge rules

One judge sub-agent receives the framed question and all 4 profile opinions (de-anonymized — the judge sees which profile said what; anonymization is only needed if you also run a peer-review round, which this 4-profile council skips). The judge does NOT average the opinions and does NOT say "it depends". It rules.

**Judge prompt template:**

```
You are the Judge of an LLM Council. 4 profiles answered independently at
4 different temperatures (0.2 Contrarian, 0.3 Executor, 0.6 First Principles,
1.0 Expansionist). Your job is to rule between their 4 opinions.

The question:
---
[framed question]
---

THE 4 OPINIONS:
**Contrarian (t=0.2):** [opinion]
**Executor (t=0.3):** [opinion]
**First Principles (t=0.6):** [opinion]
**Expansionist (t=1.0):** [opinion]

Produce the council verdict with this exact structure:

## Where the profiles agree
[Points 2+ profiles converged on independently. High-confidence signals.]

## Where the profiles clash
[The genuine disagreements. Present each side, name the profiles, and say
WHY reasonable profiles disagree — often it is the temperature: low-t
profiles see flaws the high-t profiles wave away.]

## The ruling
[A clear, binding recommendation. Pick a side or synthesize — but rule.
The judge may side with the minority if its reasoning is strongest.]

## The one thing to do first
[A single concrete next step. One thing.]
```

### Step 4: report and transcript

Present the verdict to the user in chat, and save the full transcript as `council-transcript-[timestamp].md` in the workspace: original question, framed question, all 4 profile opinions (with temperatures), and the judge's full ruling.

## Important notes

- **Always spawn all 4 profiles in parallel.** Sequential spawning wastes time and lets earlier answers bleed into later ones.
- **Keep the temperatures.** The spread between t=0.2 and t=1.0 is what makes the clashes visible; collapsing them collapses the council.
- **The judge rules, it does not summarize.** If the judge answers "it depends", send it back.
- **Don't council trivial questions.** One right answer means just answer it.

---

Methodology adapted from [Andrej Karpathy's LLM Council](https://x.com/karpathy); upstream skill by tenfoldmarc/llm-council-skill (no upstream license file; included with the author's repo as-is).
