# Domain glossary

**Use these meanings when discussing the product.** English documentation preserves Swedish terms where they identify a local concept. [Documentation index](README.md)

| Term | Meaning in this project |
| --- | --- |
| AB / aktiebolag | Planned Swedish limited company operating the platform and keeping its own accounts. |
| Egenanställningsföretag | The company that contracts/invoices for users' assignments and pays those users through payroll. |
| Invoicing user | Individual using the service to invoice without their own company; not the same business role as the AB's own staff. |
| Client / customer / uppdragsgivare | Party buying and being invoiced for an assignment. |
| Assignment / uppdrag | Work/project linked to a user and client, with the relevant agreement in place. |
| Personnummer | Swedish personal identity number used in identity and age/cohort inputs; not by itself proof of current residence or every tax status. |
| Invoice / faktura | Fiscal billing document issued by the company; distinct from receipt of payment. |
| Invoice line | Description, quantity, unit, VAT-exclusive unit price and calculated amount. |
| Collection / inbetalning | Incoming money actually received; may be partial, excessive or initially unidentified. |
| Allocation | Portion of a collection associated with a specific outstanding invoice balance; excess must not automatically fund payroll. |
| OCR | Structured payment reference used for reconciliation; not optical receipt-image recognition in this context. |
| VAT / moms | Value-added tax. Invoice output VAT and eligible receipt input VAT have different roles. |
| Commission | Company's fee charged when issuing user salary, selected by whole-base tiers. Not the gross profit shown by finished company accounts. |
| Recovery | Approved amount taken from a later collection before calculating a new user salary, or separately billed to the user; exact legal/tax model remains open. |
| Credit note / kreditfaktura | Separate correcting document linked to an original invoice; not a loan, cash refund or soft deletion. |
| Soft delete | Visibility change preserving the record. It does not erase audit history or perform fiscal cancellation. |
| ROT/RUT claim record | Internal record linked to a tax-authority request, displayed alongside invoices but not a second fiscal invoice. |
| Utlägg / expense receipt | User-funded expense submitted with image/PDF evidence for administrative review. The eligible reimbursement/input VAT must be validated. |
| Tjänsteställe | Work location relevant to classifying travel; not every trip to a client's premises is a tax-exempt service trip. |
| Tjänsteresa | Qualifying service travel, distinguished from ordinary commuting. |
| Bilersättning | Mileage reimbursement; agreed MVP allowance is SEK 2.50/km for approved qualifying own-car service trips. |
| Mil | Swedish distance unit: 10 kilometres. SEK 25/mil equals SEK 2.50/km. |
| Salary budget | Amount funding gross user salary plus employer contributions after the agreed collection adjustments. Not itself gross or net salary. |
| Gross salary / bruttolön | Salary before employee withholding; employer contributions are additional company costs. |
| Employer contributions / arbetsgivaravgifter | Company contribution on the applicable payroll basis; not universally 31.42%. |
| Withholding / skatteavdrag | Tax withheld from gross salary; not the employer contribution. |
| Jämkning | Tax-authority adjustment decision that administration may record to override the baseline withholding treatment when applicable. |
| Net salary / nettolön | Gross salary minus withholding; total cash payment may also include approved reimbursements. |
| Bonus | Accumulated 10% of charged commission, redeemed as a payroll-cost budget, with no second commission or VAT on redemption. |
| Payslip / lönespecifikation | User-visible salary breakdown, downloadable as a Swedish PDF. |
| Kollektivavtal | Collective agreement affecting employment conditions; no specific agreement has been chosen. |
| AGI / arbetsgivardeklaration på individnivå | Employer declaration with individual payroll information; distinct from paying money to the tax account. |
| K2 / K3 | Accounting/reporting frameworks, not file formats. K2 is the provisional planning choice, pending eligibility validation. |
| Årsredovisning | Annual accounts/report, with the agreed human review before finalization. |
| iXBRL | Inline XBRL: tagged, human-readable structured annual-report format used for digital filing. A generated file is not a completed filing. |
| TPP / QWAC | Third-party banking-provider role / qualified website-authentication certificate appearing in evaluated banking API access requirements. Not adopted project dependencies. |
| Local banking simulator | Planned internal test substitute for a real banking provider. It does not move real funds or prove production-bank compatibility. |

See [source register](sources.md) for official context and [open decisions](open-decisions.md) for unresolved treatment. A glossary definition must not override a detailed product rule or supply missing legal approval.
