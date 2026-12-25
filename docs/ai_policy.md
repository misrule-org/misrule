# AI Policy

AI, regardless of dogma or opinion, likely touches our lives in some way every single day. This is not an endorsement of the technology but acknowledgment that for better or worse it is here. We do endorse every individual and organization working towards change in areas where AI has negative ecological, economic, ethical, and societal impacts. It is every individuals choice how to use and engage with this technology and we encourage them to seek out options and use cases which are ethical and reduce harm on the environment and society.

As we are not the AI police, and only responsible for our own decisions and lives, we choose rely on standards and community conduct policy in order to hold ourselves accountable. The contents of this policy may change at any time based on technology, usage, or legal reasons at the owners discretion.

## Rules

1. You *should* disclose any content or code that has been wholly created by an AI or LLM, regardless of whether the LLM modified your own work, or you modified something the LLM wrote.
2. You *should* include a brief explanation of the AI or LLM usage with your disclosure.
    - "Used Claude to translate to English"
    - "Used ChatGPT to summarize"
    - "Used Claude to create boilerplate code for refactor"
3. You *do not* need to disclose usage if you wrote your own code or content based on what an LLM explained or taught you. So long as the result has been wholly written by you and not just typed verbatim from the LLM output.
4. Users found to be repeatedly misrepresenting LLM generated content as their own wholly user made content may be restricted from participation.

### How to Disclose AI Usage

There are several methods based on the context of the disclosure.

* **GitHub Comments or Discussions**: Add a section near the top like `AI Disclosure: Used Claude to help with wording and explanation.`.
* **Code and Documents**: Text or Markdown documents may contain a disclosure in the footer if appropriate. You should *not* add disclosures directly in the code. These should be included in commits and PRs to allow us to build a history of AI content which at a later date may not actually be in the codebase anymore.
* **PRs**: PR templates will include fields for AI disclosure, be sure to fill them out.
* **Git Commits**: Use the following trailer `Assisted-by: <model>`. Do not use the `Co-Authored by:` trailer as LLMs may hold no legal ownership or responsibility for the code committed.

## Responsibility

Using AI or LLM's does not absolve you from responsibility, and **you**, as the human being in this relationship, are ultimately responsible for your actions. Regardless of whether you wrote every line by hand or an LLM did it from a prompt.

* You may not blame the LLM or AI, it is a tool which you chose to use. You remain responsible for any copyright, licensing, bugs, poor code, bad commits, funky PRs, or comments.
* You are responsible for the quality of code, the documentation, the tests and for understanding exactly what the code does and why it was written the way it was.
* You are responsible for following the coding standards of this organization, and for any projects in its repos which may have additional coding standards and rules.
* You are responsible for any discussion posts, comments, commit messages, PR descriptions and being able to respond and discuss the content of those messages.
* You are responsible for following the community guidelines in all of your interactions with this organization or project.

## Suggestions

We have suggestions for ways in which AI may be used while working on this project, but do not enforce these as hard rules, instead expecting users to abide by the above responsibilities and any community guidelines or code standards. Again… we are not the AI police.

### Communication

For a wide variety of reasons, LLMs or machine-translation tools are required to ensure access for community members. Our suggestion is that when using these tools the user remains the author and authority of their voice.

✅ **OKAY**:

- Using LLMs to help summarize or explain content written by others.
- Using LLMs or machine-translation to convert communication between your native dialect and English.
    - When using translations of your own words, try to include your original writing in your preferred dialect so others who are fluent may help with understanding as automatic-translation is prone to errors or misunderstanding.

❌ **AVOID**:

- Using LLMs to generate a response or post responses for you. Write a response in your own words before using the LLM to refine, translate, expand or modify.
    - *Always* read the modified version before posting to ensure it still reflects your intentions and tone.

### Code

While LLMs are capable of generating massively complex codebases, ultimately the code/PRs must pass the standards of this organization or project. Human intuition and reasoning, as well as understanding and learning may be best supported by following these suggestions.

✅ **OKAY**:

- Using LLMs to explain how existing code works.
- Using LLMs to check your code and provide suggestions.
- Using LLMs to brainstorm solutions and ideas.
- Using LLM generated code as inspiration or an example for how to implement the code yourself.
- Using LLMs to help with trivial or repetitive tasks like entering data or adding a boilerplate comment to the file.

❌ **AVOID**:

- Using overly aggressive autocompletion models. Rapidly accepting suggestions is likely to produce incomprehensible and poor code.
    - Autocomplete for snippets, common patterns, and finishing what you were literally about to write is okay.
- Using LLMs to perform large changes, write tests, or documentation directly in the codebase.
    - LLMs if not prompted very specifically may make changes outside the scope of the issue or PR which can result in unintended side-effects.
    - Tests are critical to ensuring code is functional and preventing regressions and should be written by humans for humans.
    - LLMs may use variable names, write documentation, or code in ways that are not easily human readable.

## Conclusion

Our preference would be that every line of code was written by hand and thoughtfully considered but understand that is not always possible and may be a privileged point of view. Nonetheless, we wish to reinforce our preference for the human touch and avoiding wholly LLM generated content or code.

---
*No LLMs were used in the creation of this document*
