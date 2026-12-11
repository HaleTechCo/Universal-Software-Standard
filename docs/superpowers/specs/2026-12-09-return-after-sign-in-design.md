# Return to the requested page after sign-in: design

Date: 2026-12-09. Status: approved by Zac in conversation.

## Intent

Zac opened a page deep in a website. The site sent him to sign in. After he
signed in, the site showed its home page, not the page that he asked for. A web
UI that signs users in and loses the page that they asked for has a defect. USS
has no rule for it now.

## Goals

- One new MUST rule: after sign-in, the user sees the page that they asked for.
- The same rule closes the open redirect (CWE-601) that a naive return target
  makes.

## Non-goals

- Re-sending a form that was submitted after the session expired. The rule
  returns the user to the page, not to the lost submission.
- Native desktop and mobile apps that open from a link. USS has no fact for
  them yet.
- A required mechanism. The rule judges the result.

## Anti-goals

- A rule that makes projects accept any return target. That trades a
  usability defect for a security defect.

## Approaches

1. **One usability rule with both parts** (picked). The rule requires the
   return and limits it to pages of the software. A project cannot meet one
   part and miss the other.
2. A usability rule for the return and a security rule for the open redirect.
   Rejected: the return alone pushes projects to an open redirect, and the
   two parts are tested together.
3. A rule that requires a return parameter in the URL. Rejected: a value in
   the server session, a cookie, the `state` of an OpenID Connect sign-in and
   the `RelayState` of a SAML sign-in also work.

## The rule

- **ID:** USS-UX-012, the next free number at the end of
  `standard/core/usability.md`. Put it in a new section, "Web interfaces".
- **Title:** Return to the requested page after sign-in.
- **Level:** MUST. Every web framework supports it, and any team can meet it
  (conventions, "Choosing a level").
- **Applies when:** `has-web-ui and handles-authentication`.
- **Category:** Accessibility & Usability.
- **Requirement:** After sign-in, the software shows the page that the user
  asked for, with its query string. It returns the user only to its own
  pages, or to a destination on an allowlist that the project keeps. For any
  other target, it shows its default page.
  Changed on 2026-12-10 after the final review: an allowlist that the project
  keeps is allowed, as ASVS 3.7.2 allows.
- **Verify cases:**
  - Signed out, open a page deep in the software, with a query string. Sign
    in. The software shows that page with its query string.
  - Let a session expire while a page is open. Go to another page and sign in
    again. The software shows that page.
  - Do both cases through each external identity provider, and with each
    second factor that the software offers.
  - For each way that the software takes a return target from a request (a
    query parameter, a form field, a cookie or a header), give a target on
    another site: `https://example.invalid/`, `//example.invalid/` and
    `/\example.invalid/`, and that the allowlist does not hold. The
    browser stays on the software's own pages.
- **Rationale points:** the defect that Zac saw; the mechanism is free; the
  same-site limit stops an attacker from sending users to a site of the
  attacker through the sign-in page.
- **References:** CWE-601; the OWASP Unvalidated Redirects and Forwards Cheat
  Sheet; the matching OWASP ASVS 5.0 requirement.

## Left to the builder

- The exact wording of the rule, in the style of `standard/conventions.md`.
- The number of the ASVS 5.0 requirement. Read the source before citing it.
- The CHANGELOG entry and each count or list that a new rule changes.
- A note on the trade-off between mechanisms is optional: a cookie or a session
  holds one target for each browser, so two tabs can overwrite each other.
