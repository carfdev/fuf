# Source register and evidence limits

**Owner decisions establish product intent; official sources explain external constraints.** Neither proves that code exists or that the complete future business is compliant.

Research baseline: **2026-12-10**. Recheck current rules, years, formats and access conditions before implementation depends on them or real-company use. [Documentation index](README.md)

## Business decisions

The reference library records the planning conversation and its final corrections. It is not a quotation of an external model company's terms. In particular, commission brackets, reimbursement priority, retained commission and refund-recovery routes are owner decisions, not rules imposed by a tax authority.

User-reported adviser validation of the bonus arrangement is recorded as such; no signed contract, legal opinion or accounting policy was reviewed in this repository.

## Tax, payroll and legal context

| Source | Used for | Limit |
| --- | --- | --- |
| [Skatteverket: egenanställningsföretag](https://www.skatteverket.se/foretag/arbetsgivare/egenanstallningsforetag.4.57cadbbd15a3688ff445d2a.html) | Prior agreements, company obligations, salary timing, withholding, expense and travel context | Does not validate this product's contracts or all proposed calculations. |
| [Skatteverket: employer contributions](https://www.skatteverket.se/foretag/arbetsgivare/arbetsgivaravgifterochskatteavdrag/arbetsgivaravgifter.4.233f91f71260075abe8800020817.html) | Age/cohort/date exceptions and monthly youth thresholds | Rates are time-dependent; read the table for the relevant payment year. |
| [Skatteverket: 2026 amounts and percentages](https://www.skatteverket.se/privat/skatter/beloppochprocent/2026.html) | 2026 examples and contribution context | Not an evergreen statutory rate table. |
| [Skatteverket: travel and mileage](https://www.skatteverket.se/foretag/arbetsgivare/lonochersattning/traktamenteochbilersattning.4.361dc8c15312eff6fd1703e.html) | Qualifying own-car service-travel allowance of SEK 25 per Swedish mil for 2025/2026 | Not every work-related or approved journey is tax-exempt. |
| [Skatteverket: invoicing rules](https://www.skatteverket.se/foretag/moms/saljavarorochtjanster/fakturering.4.58d555751259e4d66168000403.html) | Credit/amending invoices and original-invoice reference | Does not turn soft deletion into fiscal cancellation. |
| [Employer set-off law, SFS 1970:215](https://data.riksdagen.se/dokument/sfs-1970-215.html) | Limits involving employment-remuneration claims | Whether the proposed future-collection recovery falls within it needs case/contract analysis. |
| [Kronofogden: employer set-off](https://kronofogden.se/du-har-krav-mot-nagon/du-vill-fa-ditt-beslut-genomfort-verkstallighet/arbetsgivaren-kan-ha-ratt-till-kvittning) | Consent and conditions for salary set-off | Not a ruling on this business's exact recovery mechanism. |
| [Skatteverket: correcting AGI](https://www.skatteverket.se/foretag/arbetsgivare/lamnaarbetsgivardeklaration/rattaenarbetsgivardeklaration.4.2cf1b5cd163796a5c8b6698.html) | Salary repayment/correction context | Commercial refunds are not automatically payroll overpayments. |
| [Spiris: customer overpayment](https://support.spiris.se/visma-forening/content/faq/fakturering-inbetalning-kund-betalat-for-mycket.htm) | Practical example of refund/customer-credit separation | Vendor guidance, not legal authority or an adopted accounting-system dependency. |

## Company accounting and labor

| Source | Used for | Limit |
| --- | --- | --- |
| [BFN: annual-report questions](https://www.bfn.se/fragor-och-svar/arsredovisning/) | K2/K3 framework and eligibility context | K2 remains provisional for the future AB. |
| [Unionen: understanding a payslip](https://www.unionen.se/rad-och-stod/kolla-din-lonespecifikation) | Common current-month fixed-salary and next-payroll adjustment practice | Chosen MVP policy must fit contracts and applicable agreement. |
| [Unionen: payday](https://www.unionen.se/rad-och-stod/utbetalningsdag-lon) | Contractual payment-date and preceding-bank-day context | Does not define this product's complete holiday calendar. |
| [Verksamt: collective agreements and insurance](https://verksamt.se/personal-rekrytering/kollektivavtal-arbetsmiljo) | Additional insurance obligations and employer context | No agreement, pension plan or insurer is selected. |
| [Unionen: collective-agreement conditions](https://www.unionen.se/rad-och-stod/om-kollektivavtal) | Working time, overtime, holiday, sickness, pension and insurance terms | Not a universal formula implementable without the actual agreement. |

## Integration formats and access

| Source | Used for | Limit |
| --- | --- | --- |
| [BankID: environments](https://www.bankid.com/utvecklare/guider/teknisk-integrationsguide/miljoer) | Official test environment and test identity/certificate setup | Test identities and certificates are not production onboarding. |
| [Skatteverket: ROT/RUT schemas](https://www.skatteverket.se/foretag/etjansterochblanketter/allaetjanster/schemalagerxml/rotochrutforetag.4.71004e4c133e23bf6db800063583.html) | XML request import, JSON decision export | Not proof of a public submission API or sandbox. |
| [Skatteverket: AGI technical information](https://www.skatteverket.se/foretag/arbetsgivare/lamnaarbetsgivardeklaration/tekniskbeskrivningochtesttjanst/tekniskbeskrivning11182.4.7eada0316ed67d7282a791.html) | Separate employer-declaration tests and format documentation | A file validator is not the same as API sandbox access or signed submission. |
| [Bolagsverket: digital annual-report API](https://bolagsverket.se/apierochoppnadata/lamnaforetagsinformation/apifordigitalinlamningavarsredovisningochrevisionsberattelse.5935.html) | iXBRL format and supported report frameworks | Format generation is not production filing approval. |
| [Bolagsverket: connecting and testing](https://bolagsverket.se/apierochoppnadata/lamnaforetagsinformation/digitalinlamningavarsredovisningochrevisionsberattelse/apiforanslutningtilldigitalinlamningavarsredovisningochrevisionsberattelse.5936.html) | Test-file preparation and test bench | Direct inspection encountered an anti-bot page; exact API access without a company remains unconfirmed. |
| [Bolagsverket: submission workflow](https://bolagsverket.se/sjalvservice/etjanstersjalvservice/lamnainarsredovisningendigitalt/saharlamnarduinarsredovisningendigitalt.1667.html) | Connected-software upload and representative signature | An administrative app role is not automatically a company signatory. |
| [Nordea: corporate API overview](https://documentation.nordeaopenbanking.com/compliance/corporate/overview) | Sandbox/production distinction and access conditions | No production bank selection or complete OCR/payroll/tax coverage established. |
| [Lunar: sandbox](https://docs.openbanking.lunar.app/sandbox) | Simulated SEK accounts and payment lifecycle | Public access instructions require TPP/QWAC; not ordinary business-account API-key access. |
| [Lunar: security](https://docs.openbanking.lunar.app/registration/security_model) | Certificate and registration conditions | Does not meet the agreed email/password-only provider-onboarding constraint. |
| [Lunar: accounts](https://docs.openbanking.lunar.app/api-overview/accounts) | OCR reference when available | OCR is not present for all movements. |
| [Lunar: payments](https://docs.openbanking.lunar.app/api-overview/payments) | Transfer/giro functions and production authorization | Sandbox auto-approval does not imply unattended production payments or a dedicated payroll API. |

## Security guidance

| Source | Used for |
| --- | --- |
| [NIST: zero-trust architecture](https://www.nist.gov/publications/zero-trust-architecture) | Private network location does not replace identity and permission checks. |
| [OWASP: authorization](https://cheatsheetseries.owasp.org/cheatsheets/Authorization_Cheat_Sheet.html) | Least privilege, default denial and per-operation authorization. |
| [OWASP: authentication](https://cheatsheetseries.owasp.org/cheatsheets/Authentication_Cheat_Sheet.html) | Reauthentication for sensitive payment-detail changes. |
| [RFC 1122](https://www.rfc-editor.org/rfc/rfc1122.html) | Loopback belongs to the host; a remote VPN connection alone does not expose a loopback-only listener. |

No provider account, production credential, real transfer or official filing was created during this planning research. Provider documentation and dates can change independently of this reference baseline.
