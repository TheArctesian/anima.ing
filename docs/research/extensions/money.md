# Record: research pass for Money (XP-06), 2026-12-05

| Item | Value |
| --- | --- |
| Document | A record of one research pass. It adds no requirement and decides nothing (PLN-010). |
| Extension | XP-06 Money: [extensions-plan.md](../../plans/extensions-plan.md) Section 4.7; work item [XP-06](../../work-items/extensions/XP-06.md) |
| Date | 2026-12-05 |
| Method | Public pages and public repositories only, read on 2026-12-05. No account, sign-up, trial, form, login or download (one exception: Section 1). |
| Owner of the result | [extensions-plan.md](../../plans/extensions-plan.md) Section 4.7 and Section 7 (OD-E3, OD-E10) |
| Language | ASD-STE100 Simplified Technical English (STE) |

On 2026-12-05 the operator stopped all extension decisions, because the extensions had no research passes. This record is the research pass for Money (XP-06). It covers SimpleFIN Bridge and the four US accounts of OD-E3, other read-only aggregators, the statement formats of the statement-upload sources, and open-source finance applications. Sections 3.4 and 3.5 and the row OD-E10 come from a second pass of the same day.

## 1. Rules of this pass

- Public pages and public repositories only. No account was made and nothing was downloaded.
- No price, cost or funding amount is written here (R-434). "Free", "paid" and "needs an account" are the only words of money.
- Licence names are quoted from each repository. This record is not legal advice and does not interpret a licence or terms.
- This record adds no requirement (PLN-010). The owner of each requirement is the plan.
- GitHub repositories were read with `gh api` (repository, licence, readme, folder lists and single files). No repository was cloned.
- The institution search of SimpleFIN Bridge is a page address with a query word (an HTTP GET). This pass read the result pages for eight institution names. It sent no e-mail, sign-in or personal data. It did not use the "Request institution" form.
- Some answers come from web search result text, not from a primary page. Each such fact is in Section 7.
- One read of the ECB history address gave its ZIP file in place of a page. Nobody opened or used the file, and it was deleted. The ECB facts come from the ECB HTML page (P60).

## 2. What was read

| No. | Source | Address | Read on | What it gave |
| --- | --- | --- | --- | --- |
| 1 | Plan, Sections 1.1, 4.7 and 7 | [extensions-plan.md](../../plans/extensions-plan.md) | 2026-12-05 | EXT-000, MON-001 to MON-016, the source table, the rows OD-E3 and OD-E10 |
| 2 | Work item XP-06 | [XP-06.md](../../work-items/extensions/XP-06.md) | 2026-12-05 | "Done when": all 11 accounts in net worth; no duplicates from overlapping statements |
| 3 | Decision item OD-E3 | [OD-E3.md](../../work-items/decisions/OD-E3.md) | 2026-12-05 | The question: check Bridge coverage of four accounts; fall back to statement upload |
| 4 | SimpleFIN home | https://www.simplefin.org/ | 2026-12-05 | What the protocol is; all access is read-only; links |
| 5 | SimpleFIN protocol, version 2.0.0-draft | https://www.simplefin.org/protocol.html | 2026-12-05 | Setup token, claim, Access URL, `GET /accounts`, the fields, the query parameters |
| 6 | SimpleFIN protocol, version 1.0.7 | https://www.simplefin.org/protocol-v1.html | 2026-12-05 | The App Quickstart for a programmer who reads their own data |
| 7 | SimpleFIN ecosystem | https://www.simplefin.org/ecosystem.html | 2026-12-05 | 18 applications that use SimpleFIN |
| 8 | SimpleFIN Bridge home | https://beta-bridge.simplefin.org/ (bridge.simplefin.org sends a redirect to it) | 2026-12-05 | Paid, monthly or yearly; limit of institutions and apps |
| 9 | SimpleFIN Bridge developer guide | https://beta-bridge.simplefin.org/info/developers | 2026-12-05 | Request quota, 90-day window, demo token, errors |
| 10 | SimpleFIN Bridge institution search | https://beta-bridge.simplefin.org/search-institutions | 2026-12-05 | Result pages for Bank of America, Chase, Robinhood, Acorns, HSBC, Revolut, Wise, Gemini |
| 11 | SimpleFIN Bridge privacy | https://beta-bridge.simplefin.org/info/privacy | 2026-12-05 | MX is the third party that connects to institutions; data kept by MX |
| 12 | SimpleFIN Bridge terms of use | https://beta-bridge.simplefin.org/info/terms | 2026-12-05 | API usage limits; access only through the given interface |
| 13 | SimpleFIN Bridge security | https://beta-bridge.simplefin.org/info/security | 2026-12-05 | MX holds the bank credentials; sign-in with a passkey or an e-mailed code |
| 14 | Teller home, environments, institutions API | https://teller.io/, https://teller.io/docs/guides/environments, https://teller.io/docs/api/institutions | 2026-12-05 | Free development tier with real data; payments product; public institutions endpoint |
| 15 | Teller institutions endpoint | https://api.teller.io/institutions | 2026-12-05 | Not read: the address did not answer in 120 seconds |
| 16 | Plaid pricing and billing | https://plaid.com/pricing/, https://plaid.com/docs/account/billing/, https://plaid.com/docs/quickstart/ | 2026-12-05 | Trial plan, Pay as you go, products, environments |
| 17 | GoCardless Bank Account Data | https://gocardless.com/bank-account-data/, https://gocardless.com/bank-account-data/announcement | 2026-12-05 | Product page; the legacy product ended on 18 December 2023 |
| 18 | GoCardless sign-up notice | https://bankaccountdata.gocardless.com/new-signups-disabled | 2026-12-05 | New sign-ups are disabled |
| 19 | GoCardless documentation | https://docs.gocardless.com/bank-account-data/overview | 2026-12-05 | Data, regions, rate limits, history, access length |
| 20 | Enable Banking home and October 2026 changelog | https://enablebanking.com/, https://enablebanking.com/blog/2026/16/11/changelog-october-2026-675wa | 2026-12-05 | Personal-use restricted applications stay open |
| 21 | Salt Edge account information and API v6 | https://www.saltedge.com/products/account_information, https://docs.saltedge.com/v6/ | 2026-12-05 | Client statuses (Pending, Test, Live); company information; regions |
| 22 | Salt Edge coverage | https://www.saltedge.com/products/account_information/coverage | 2026-12-05 | Not read: the list of providers is not in the page text |
| 23 | TrueLayer home and Data | https://truelayer.com/, https://truelayer.com/data/ | 2026-12-05 | Business product; country sites; console sign-up |
| 24 | Akahu home, pricing, personal apps | https://www.akahu.nz/, https://www.akahu.nz/pricing, https://developers.akahu.nz/docs/personal-apps | 2026-12-05 | Free personal app for own accounts; New Zealand banks |
| 25 | MX home | https://www.mx.com/ | 2026-12-05 | Customers are institutions and fintechs |
| 26 | Finicity (Mastercard Open Finance) | https://www.finicity.com/ (redirect to mastercard.com) | 2026-12-05 | Not read: HTTP 403 to automatic reading |
| 27 | Mastercard Open Finance US documentation | https://developer.mastercard.com/open-finance-us/documentation/ | 2026-12-05 | Finicity provides the US service; data and payment products |
| 28 | HSBC HK online banking FAQ | https://www.hsbc.com.hk/digital/online-banking-faq/ | 2026-12-05 | eStatement PDF, 84 months; view windows of transactions |
| 29 | HSBC HK internet banking FAQ | https://www.hsbc.com.hk/help/faq/internet-banking/ | 2026-12-05 | Same windows; no download format named |
| 30 | HSBC HK App FAQ | https://www.hsbc.com.hk/help/faq/mobile-banking | 2026-12-05 | 2 years of account history, 60 days of card history in the app; eStatement windows |
| 31 | HSBC HK news release, 22 July 2025 | https://www.about.hsbc.com.hk/news-and-media/hsbc-continues-to-innovate-mobile-banking-experience-with-fresh-features | 2026-12-05 | 24 months of transactions; 7 years of PDF statements |
| 32 | Revolut help (statements, crypto statements) | https://help.revolut.com/en-GB/help/profile-and-plan/managing-my-account/account-statement-per-chosen-currency/ | 2026-12-05 | Not read: HTTP 403 to automatic reading |
| 33 | Bank of America online financial management FAQ | https://www.bankofamerica.com/online-banking/online-financial-management-faqs/ | 2026-12-05 | My Financial Picture: 90 days; a download with no format named |
| 34 | Chase paperless statements | https://www.chase.com/personal/mobile-online-banking/login-paperless | 2026-12-05 | Statements as PDF, up to 7 years by account type |
| 35 | Gemini credit card page | https://www.gemini.com/credit-card | 2026-12-05 | Issuer WebBank; no statement format named |
| 36 | Gemini support: manage the credit card | https://support.gemini.com/hc/en-us/articles/4407613478939-How-to-Manage-my-Gemini-Credit-Card | 2026-12-05 | Not read: HTTP 403 to automatic reading |
| 37 | Robinhood reports and statements (US) | https://robinhood.com/us/en/support/articles/finding-your-reports-and-statements/ | 2026-12-05 | PDF statements; CSV activity reports; exclusions |
| 38 | Acorns home | https://www.acorns.com/ | 2026-12-05 | Names "Account Statements" and "Account Documentation"; no format |
| 39 | Acorns help: statements and tax forms | https://help.acorns.com/hc/en-us/categories/Account_Statements_Tax_Forms | 2026-12-05 | Not read: HTTP 403 to automatic reading |
| 40 | Actual Budget documents | https://actualbudget.org/docs/advanced/bank-sync, https://actualbudget.org/docs/transactions/importing | 2026-12-05 | Bank sync providers and import formats |
| 41 | Firefly III data importer: third-party providers | https://docs.firefly-iii.org/how-to/data-importer/import/third-party-providers/ | 2026-12-05 | Not read: HTTP 403 to automatic reading. The repository gave the provider list (No. 42). |
| 42 | GitHub repositories (`gh api`) | https://github.com/actualbudget/actual, https://github.com/firefly-iii/firefly-iii, https://github.com/firefly-iii/data-importer, https://github.com/maybe-finance/maybe, https://github.com/we-promise/sure, https://github.com/beancount/beancount, https://github.com/beancount/beangulp, https://github.com/hledgerorg/hledger, https://github.com/Gnucash/gnucash, https://github.com/wealthfolio/wealthfolio | 2026-12-05 | Licence, archived state, last push, readme, provider and import folders |
| 43 | YNAB pricing, Monarch pricing, Copilot Money home | https://www.ynab.com/pricing, https://www.monarch.com/pricing, https://www.copilot.money/ | 2026-12-05 | Paid or free; named data providers |
| 44 | Web search result text (secondary) | Search engine results for HSBC HK, Revolut, Bank of America, Chase, Acorns and GoCardless | 2026-12-05 | Leads only. Each fact from them is in Section 7. |
| 45 | Developer article on GoCardless sign-ups (secondary) | https://dev.to/johnfrandsen/gocardless-bank-account-data-alternatives-what-to-use-when-signups-are-disabled-326d | 2026-12-05 | The address of the GoCardless notice page; a date for its facts. The author discloses a tie to a competing service. |
| P1 | Extensions plan, Section 4.7 Money and Section 7 row OD-E10 | [extensions-plan.md](../../plans/extensions-plan.md) | 2026-12-05 | The source table, MON-006, MON-015 and the text of OD-E10 |
| P2 | Decision item OD-E10 | [OD-E10.md](../../work-items/decisions/OD-E10.md) | 2026-12-05 | The question: one free price API for MetaMask tokens and the SimpleFIN holdings |
| P3 | CoinGecko API introduction | https://docs.coingecko.com/reference/introduction | 2026-12-05 | The Demo API is free with limited endpoints. A key is set up first. |
| P4 | CoinGecko Demo endpoint overview | https://docs.coingecko.com/demo/reference/endpoint-overview | 2026-12-05 | Demo has token price by contract address, market chart and history by date |
| P5 | CoinGecko rate limits | https://docs.coingecko.com/docs/common-errors-rate-limit | 2026-12-05 | Demo: 100 calls each minute with a Demo key. Keyless: a limit for each IP address, no number given. |
| P6 | CoinGecko API plans (Demo column only) | https://www.coingecko.com/en/api/pricing | 2026-12-05 | Demo: account, 10k calls each month, 1 year of daily history, attribution required |
| P7 | CoinGecko API terms | https://www.coingecko.com/en/api_terms | 2026-12-05 | Attribution, caching, storage and redistribution rules |
| P8 | CoinGecko API key setup | https://docs.coingecko.com/docs/setting-up-your-api-key | 2026-12-05 | A key comes from an account and the Developer Dashboard |
| P9 | CoinPaprika API documentation | https://docs.coinpaprika.com/ | 2026-12-05 | Free calls without a key; coin IDs such as `btc-bitcoin` |
| P10 | CoinPaprika API plans (Free column only) | https://coinpaprika.com/api/pricing/ | 2026-12-05 | No key or account; 20,000 calls each month for each IP; 1 year of daily history; personal use only |
| P11 | CoinCap API page | https://splash.coincap.io/ | 2026-12-05 | Free plan has an API key; 500 credits each month; 5 requests each minute |
| P12 | CoinCap terms of service | https://coincap.io/terms-of-service | 2026-12-05 | Personal-use licence; no copy or distribution without consent; no attribution rule |
| P13 | CoinDesk Data post on the free tier | https://data.coindesk.com/blogs/changes-to-coindesk-data-indices-api-free-tier-access | 2026-12-05 | The free API tier ends on 2026-05-21 (post dated 2026-04-17) |
| P14 | DefiLlama API documentation and its free endpoint list | https://api-docs.defillama.com/ and https://api-docs.defillama.com/llms-free.txt | 2026-12-05 | `coins.llama.fi` reads no key; token IDs `chain:address`; current, historical and chart endpoints |
| P15 | DefiLlama terms | https://defillama.com/terms | 2026-12-05 | Personal, non-commercial use; republication needs permission |
| P16 | Etherscan rate limits | https://docs.etherscan.io/rate-limits.md | 2026-12-05 | Free: 3 calls each second, 100,000 calls each day, selected chains only, no PRO endpoints |
| P17 | Etherscan supported chains | https://docs.etherscan.io/supported-chains | 2026-12-05 | The chains on the free tier and the chains on paid plans only |
| P18 | Etherscan API key setup | https://docs.etherscan.io/set-up-your-api-key.md | 2026-12-05 | Each request needs a key; the key needs an Etherscan account; one key for all chains |
| P19 | Etherscan PRO endpoints | https://docs.etherscan.io/resources/pro-endpoints | 2026-12-05 | `ethdailyprice`, `tokeninfo` and `addresstokenbalance` are PRO |
| P20 | Etherscan `ethprice` and `tokeninfo` references | https://docs.etherscan.io/api-reference/endpoint/ethprice and https://docs.etherscan.io/api-reference/endpoint/tokeninfo | 2026-12-05 | `ethprice` gives the latest native-token price; `tokeninfo` gives a token USD price on PRO plans |
| P21 | Etherscan API terms | https://etherscan.io/apiterms | 2026-12-05 | Free plan for personal and research use; attribution when data is shown to others; retention limits |
| P22 | Etherscan API V2 overview | https://docs.etherscan.io/etherscan-v2 | 2026-12-05 | One key, a `chainid` parameter for each request |
| P23 | Alpha Vantage support (free key) | https://www.alphavantage.co/support/ | 2026-12-05 | Free key through a form with an e-mail address; 25 requests each day |
| P24 | Alpha Vantage API documentation | https://www.alphavantage.co/documentation/ | 2026-12-05 | Free keys get the latest 100 daily points; full history and adjusted daily series are premium |
| P25 | Alpha Vantage terms of service (the page serves a PDF) | https://www.alphavantage.co/terms_of_service/ | 2026-12-05 | Licence for personal, non-commercial use |
| P26 | Twelve Data plans (Basic column only) | https://twelvedata.com/pricing | 2026-12-05 | 8 credits each minute, 800 each day; personal or internal use |
| P27 | Twelve Data documentation index | https://twelvedata.com/llms.txt | 2026-12-05 | A key from registration; the key goes in each request |
| P28 | Finnhub API documentation (rate limit and endpoint flags) | https://finnhub.io/docs/api/rate-limit | 2026-12-05 | A token on each request; 30 calls each second over all plans; stock candles need premium access |
| P29 | Finnhub terms of service | https://finnhub.io/terms-of-service | 2026-12-05 | Personal plans; no redistribution; delete data when a subscription ends |
| P30 | Finnhub plans | https://finnhub.io/pricing | 2026-12-05 | Not read: the page shows its content only through scripts |
| P31 | Tiingo plans (free column only) | https://www.tiingo.com/about/pricing | 2026-12-05 | 50 requests each hour, 1,000 each day, 500 symbols each month; 30+ years of end-of-day history; personal use |
| P32 | Tiingo documentation overview | https://www.tiingo.com/documentation/general/overview | 2026-12-05 | A free account gives a token; no redistribution; a rule for software where each user supplies a token |
| P33 | Financial Modeling Prep plans (Basic column only) | https://site.financialmodelingprep.com/developer/docs/pricing | 2026-12-05 | 250 calls each day; end of day; 5 years; stock prices for a short list of symbols only |
| P34 | Stooq historical data pages | https://stooq.com/db/h/ and https://stooq.com/q/d/?s=aapl.us | 2026-12-05 | Not read: the site sends a browser check (proof of work) to automatic readers |
| P35 | EODHD plans (free column only) | https://eodhd.com/pricing | 2026-12-05 | Registration; 20 calls each day; 1 year of end-of-day prices |
| P36 | Marketstack plans (free column only) | https://marketstack.com/pricing | 2026-12-05 | Sign-up; 100 requests each month; 1 year of history; non-commercial use |
| P37 | Massive (former Polygon.io) plans and stocks page | https://massive.com/pricing and https://massive.com/stocks | 2026-12-05 | Stocks Basic: account and key; 5 calls each minute; 2 years; end of day; personal use |
| P38 | Yahoo developer API terms | https://legal.yahoo.com/us/en/yahoo/terms/product-atos/apiforydn/index.html | 2026-12-05 | No income from the APIs without permission; Yahoo sets rate limits |
| P39 | Yahoo terms of service | https://legal.yahoo.com/us/en/yahoo/terms/otos/index.html | 2026-12-05 | No automated collection (bots, scrapers) without prior permission |
| P40 | Yahoo help: download historical data | https://help.yahoo.com/kb/SLN2311.html | 2026-12-05 | CSV download of history needs a paid Gold subscription; the page names no API |
| P41 | Ghostfolio repository | `gh api repos/ghostfolio/ghostfolio` (licence, README, `apps/api/src/services/data-provider`, `package.json`) | 2026-12-05 | Licence and the list of data providers |
| P42 | Wealthfolio repository (`afadil/wealthfolio` now resolves to `wealthfolio/wealthfolio`) | `gh api repos/wealthfolio/wealthfolio` (licence, `crates/market-data`) | 2026-12-05 | Licence and the list of market-data providers |
| P43 | Portfolio Performance repository | `gh api repos/portfolio-performance/portfolio` (licence, `name.abuchen.portfolio/.../online/impl`) | 2026-12-05 | Licence and the list of quote feeds |
| P44 | Actual Budget repository | `gh api repos/actualbudget/actual` (licence, README, `packages/docs/docs/budgeting/multi-currency.md`) | 2026-12-05 | Licence; no price source; no native multi-currency support |
| P45 | Firefly III repository | `gh api repos/firefly-iii/firefly-iii` (licence, `config/cer.php`, `app/Jobs/DownloadExchangeRates.php`) | 2026-12-05 | Licence; exchange rates only, no security prices |
| P46 | Wise personal API tokens guide | https://docs.wise.com/guides/developer/auth-and-security/personal-api-token.md | 2026-12-05 | Tokens for business accounts; the endpoints a token can use; the countries with statements |
| P47 | Wise payouts guide for small businesses | https://docs.wise.com/guides/product/send-money/use-cases/payouts-smbs.md | 2026-12-05 | The same limits; the operator can edit the access level of a token |
| P48 | Wise personal tokens page (older section) | https://docs.wise.com/api-docs/features/authentication-access/personal-tokens | 2026-12-05 | Business accounts can make a personal token; no other detail |
| P49 | Gemini API roles | https://developer.gemini.com/roles.md | 2026-12-05 | What the Auditor role can read; a new key gets the Trader role |
| P50 | Gemini rate limits | https://developer.gemini.com/rate-limit.md | 2026-12-05 | Public: 120 requests each minute. Private: 600 requests each minute. |
| P51 | Gemini notional balances endpoint | https://developer.gemini.com/trading/rest-api/fund-management/get-notional-balances.md | 2026-12-05 | Balances with a value in a selected currency; the Auditor role can call it |
| P52 | Gemini list candles endpoint | https://developer.gemini.com/trading/rest-api/market-data/list-candles.md | 2026-12-05 | Public candles, time frames from 1 minute to 1 day |
| P53 | Coinbase App API key authentication | https://docs.cdp.coinbase.com/coinbase-app/authentication-authorization/api-key-authentication.md | 2026-12-05 | CDP Secret API keys; ECDSA only; API access is off until the account holder turns it on |
| P54 | Coinbase Advanced Trade scopes | https://docs.cdp.coinbase.com/coinbase-app/advanced-trade-apis/rest-scopes.md | 2026-12-05 | The `view`, `trade` and `transfer` scopes for each endpoint |
| P55 | Coinbase App rate limiting | https://docs.cdp.coinbase.com/coinbase-app/api-architecture/rate-limiting.md | 2026-12-05 | 10,000 requests each hour for each API key |
| P56 | IBKR Client Portal guide: Flex Web Service | https://www.ibkrguides.com/clientportal/performanceandstatements/flex-web-service.htm | 2026-12-05 | Account types; token, expiry time and optional IP address |
| P57 | IBKR Flex Web Service API pages | https://www.interactivebrokers.com/docs/web-api/flex-web-service/introduction.md, .../client-portal-configuration.md, .../using-flex-web-service/generate-the-report.md, .../using-flex-web-service/retrieve-the-report.md, https://www.interactivebrokers.com/docs/web-api/api-reference/send-request.md | 2026-12-05 | Two-step request; 1 request each second, 10 each minute for each token; 365 days at most |
| P58 | IBKR reporting reference: Open Positions | https://www.ibkrguides.com/reportingreference/reportguide/openpositions_default.htm | 2026-12-05 | Each position has a close price and a value on the report date |
| P59 | IBKR Campus Flex Web Service page | https://www.interactivebrokers.com/campus/ibkr-api-page/flex-web-service/ and https://ibkrcampus.com/docs/web-api/flex-web-service/introduction.md | 2026-12-05 | Not read: HTTP 403 and 404, and the ibkrcampus.com host refuses automatic reading |
| P60 | ECB euro foreign exchange reference rates | https://www.ecb.europa.eu/stats/policy_and_exchange_rates/euro_reference_exchange_rates/html/index.en.html | 2026-12-05 | About 16:00 CET each working day; 29 currencies; CSV, XML and RSS; information purposes only |
| P61 | ECB Data Portal API overview | https://data.ecb.europa.eu/help/api/overview | 2026-12-05 | Not read: HTTP 503 |
| P62 | SimpleFIN protocol | https://www.simplefin.org/protocol.html | 2026-12-05 | The Account object has a balance and transactions, and no holdings fields |

Rows P1 to P62 are the sources of the second pass (Sections 3.4 and 3.5, and the row OD-E10).

## 3. Facts

### 3.1 SimpleFIN Bridge

What it is:

- SimpleFIN is a protocol for read-only financial data. The home page says that all access is read-only. It compares the protocol to RSS.
- SimpleFIN Bridge is a server of the protocol for institutions that have no SimpleFIN server. bridge.simplefin.org sends a redirect to beta-bridge.simplefin.org.
- The Bridge names one upstream aggregator: MX. The privacy page names MX as the third party for connecting to institutions. The security page says MX holds the bank credentials.
- MX keeps account and transaction data until the person deletes the connection. MX removes it within two weeks after the deletion (privacy page).
- The Bridge says that it keeps no banking data itself. Sign-in uses a passkey or an e-mailed code (security page).

Who can use it:

- A private person can use it. The Bridge home page has a sign-in for individual users and a separate section for developers.
- The version 1 App Quickstart addresses a person who reads their own data. It says: "If you are a programmer, and want programmatic access to your financial data".
- The terms do not separate personal use from business use. They permit access only through the interface and the instructions that SimpleFIN gives, within the published API limits.
- The Bridge is paid, monthly or yearly. The home page names no trial.
- One account can connect up to 25 institutions and 25 apps (home page).
- The search page says that the Bridge supports only US and Canadian institutions, and the US or Canadian versions of international institutions.

How access works (protocol version 2.0.0-draft and the developer guide):

1. The person gets a Setup Token from the Bridge and gives it to the application. The token is a Base64-encoded claim URL.
2. The application sends `POST` to the claim URL once. The answer is an Access URL with Basic Auth credentials. The token is then spent.
3. The application sends `GET {Access URL}/accounts` with `version=2`. The person can disable an Access URL at any time.
4. A 403 answer to a claim means that the token is not valid or was claimed before. The protocol says that this can mean that someone else has the data.

What data it gives:

| Item | Fields |
| --- | --- |
| Account set | `errlist`, `connections`, `accounts` (the field `errors` is deprecated) |
| Connection | `conn_id`, `name`, `org_id`, `org_url`, `sfin_url` |
| Account | `id`, `name`, `conn_id`, `currency`, `balance`, `available-balance` (optional), `balance-date`, `transactions` (optional), `extra` (optional) |
| Transaction | `id`, `posted`, `amount`, `description`, `transacted_at`, `pending`, `extra` |
| Query parameters | `start-date`, `end-date`, `pending=1`, `account` (can repeat), `balances-only=1`, `version` |

- Neither protocol page names holdings. The Sure application has a field `raw_holdings_payload` for SimpleFIN accounts (Section 4). This suggests that the Bridge sends holdings for some accounts (Not verified on a SimpleFIN page).
- The application is to show the `errlist` items to the person (developer guide).

Access rules (developer guide):

- Expect 24 requests or fewer each day. There is a small margin above this, more during setup.
- The quota refills during the day. Requests for all accounts and requests for one account have separate quotas.
- Too many requests first give warnings in the errors. Continued overuse can disable the Access Token.
- One request covers 90 days at most. The total history depends on the institution.
- The guide advises a request at a random minute of the hour and an overlap of about 5 days between windows.
- The Bridge is for daily updates of transaction data.

The four US accounts of OD-E3 and the other accounts of Section 4.7 (institution search, read 2026-12-05). The search needs no sign-in. It shows names only, not account types.

| Account in Section 4.7 | Search word | Result on the public search page |
| --- | --- | --- |
| Bank of America, bank | Bank of America | Listed: "Bank of America" (one of 15 results, with Merrill Lynch and other Bank of America entries) |
| Chase, credit card | Chase | Listed: "Chase Bank" (one of 8 results). The page does not say if this entry includes Chase credit cards. |
| Robinhood, investments | Robinhood | Listed: "Robinhood". Two other entries are "Not yet supported": "Robinhood Gold Card" and "Robinhood Banking". |
| Acorns, investments | Acorns | Listed: "Acorns" (1 result) |
| HSBC HK, bank | HSBC | Not listed. The results are "HSBC (US)", "HSBC Commercial" and "HSBC (Français)". |
| Revolut, bank | Revolut | Not listed. No result. |
| Wise, multi-currency | Wise | "Wise" is "Not yet supported". |
| Gemini, credit card and exchange | Gemini | "Gemini" is "Not yet supported". |

- To get a notice when an unsupported institution changes state, the person signs in. This pass did not sign in.
- The ecosystem page lists 18 applications. Actual Budget is one. Only MoneyMatter is described as open source there.

### 3.2 Other aggregators

The question for each is MON-011: can a private person get access, with no company account? The columns give what the public pages say.

| Aggregator | Region | Access for a private person (public pages) | Read-only | Four US accounts | HSBC HK | Revolut |
| --- | --- | --- | --- | --- | --- | --- |
| Teller | US (Not verified: the home page names ACH and Zelle, but no region) | Development environment: free, real bank data, 100 enrollments in total. Production: paid, needs Know Your Business verification. Needs an account. | No as a whole: it has a "Make Payment" product (Zelle, ACH) next to accounts, balances and transactions | Not read: the public institutions endpoint did not answer | No (Not verified) | No (Not verified) |
| Plaid | Trial plan: US and Canada only | Trial plan: free, for new teams, 10 production Items, real data, after identity verification. "Pay as you go" is paid and described for individuals and solo developers. Needs an account. | The pages do not say. Products include Transactions, Balance, Investments, Liabilities and Statements. | Not verified: no public list was read | Not verified | Not verified |
| GoCardless Bank Account Data (formerly Nordigen) | EEA and UK | No new access: new sign-ups are "currently disabled" (sign-up notice page) | Yes: account information only (details, balances, transactions) | No: not in the region | No | Not verified |
| Enable Banking | EEA (30 countries) | Yes: a person can make a restricted application to connect their own accounts. Since late October 2026 an AI assistant gives the support. Free or paid: Not verified. | Account information is one product; payment initiation is another | No: not in the region | No | Not verified |
| Salt Edge | Europe, UK "and beyond" | No: company information is needed to leave Pending. Pending allows only fake providers. The documents define a Client as a legal entity with an Open Banking licence. | Account information and payment initiation are separate products | Not verified: the coverage list was not in the page text | Not verified | Not verified |
| TrueLayer | UK and EU (country sites for the UK, Ireland, Germany, Spain, France, Italy) | Not verified: the pages address businesses. A console sign-up exists. | Not stated. Data and payment products. | No (Not verified) | No (Not verified) | Not verified: Revolut appears only as a customer story, not as coverage |
| Akahu | New Zealand | Yes: a personal app is free, for one user and only their own accounts | Yes for a personal app: account information; payments are not supported | No | No | No |
| MX | US (Not verified) | No: its customers are institutions and fintechs. The home page has no self-serve sign-up. | Not stated. The home page also lists actions such as deposit switching. | Through SimpleFIN Bridge only (Section 3.1) | No | No |
| Finicity (Mastercard Open Finance) | US | Not verified: the main page was not read (HTTP 403). The documentation names "consumer and small business applications" and gives no self-serve path. | No as a whole: the Pay products include deposit switching and bill payments | Not verified | No | No |

Access rules that the pages give:

- GoCardless: a bank can limit access to 4 calls each day for each account and each endpoint. History is up to 24 months. Access lasts up to 90 days, then the person connects again.
- Akahu personal app: a scheduled refresh each day; a manual refresh has a rest period of 1 hour.
- Salt Edge Test status: live providers, up to 100 connections, for 90 days.
- Teller development: deleting an enrollment does not free a place in the 100.
- Plaid Trial: removing an Item does not free a place in the 10.

No aggregator read in this pass names HSBC in Hong Kong. None of them names a Hong Kong region.

### 3.3 Statement formats

| Source account | Statement | Transaction download | Page read | Notes |
| --- | --- | --- | --- | --- |
| HSBC HK, bank | eStatement as PDF. Up to 84 months (7 years) for many accounts; 24 months for investment and securities eStatements. eAdvice: 3 months. Download only in Online Banking, not in the app. | No public page read names a download format (Not verified) | Nos. 28 to 31 | The online banking FAQ gives 60 days of history for credit card and investment accounts. The app FAQ gives 2 years for current, savings and Gold accounts. |
| HSBC HK, credit card | eStatement as PDF (same FAQ) | Not verified | Nos. 28 to 30 | Only 60 days of card history are on screen. A monthly statement upload covers the rest (MON-014). |
| HSBC HK, Lite Mode | A report of 7 years of transactions, as a PDF, by the next working day (news release of 22 July 2025) | — | No. 31 | The same release gives 24 months of transactions in the app and Online Banking. The FAQ pages give shorter windows. |
| Revolut | Not read (HTTP 403) | Not read | No. 32 | Search result text: PDF or Excel for each currency account; a crypto statement in the app (Section 7) |
| Bank of America, bank | Not read on a primary page | The FAQ read names a download, but no format | No. 33 | My Financial Picture shows 90 days. Forum posts say that QFX ended and that CSV and QBO remain (Section 7). |
| Chase, credit card | PDF. Up to 7 years, by account type. | Not read on a primary page | No. 34 | Search result text names CSV, QFX, QBO and QIF (Section 7) |
| Gemini, credit card | Not read (HTTP 403 on the support page) | Not read | Nos. 35, 36 | The card page names the issuer, WebBank, and no statement format or card API |
| Robinhood, investments | Monthly statement as PDF, for each month with activity. A quarterly statement for a quarter with no monthly statement. Ready in about two weeks. | Account activity report as CSV, for brokerage and retirement accounts. Futures, crypto and spending activity are not in it. | No. 37 | A report takes about 2 hours, up to 24 hours. A realized gain and loss report comes as a CSV through chat support. Tax forms are in a separate tax centre. |
| Acorns, investments | Not read (HTTP 403 on the help page) | Not read | Nos. 38, 39 | The home page names "Account Statements" and "Account Documentation", with no format |

### 3.4 Read-only access of the other sources

| Source | What is read-only | Account needed | Limits (as the docs state) | Prices for holdings (MON-015) |
| --- | --- | --- | --- | --- |
| Wise personal API token | The docs name no read-only scope. The operator "can edit the token name and access level" (P47); the docs do not name the levels. | A Wise business account; 2-step verification to make the token (P46) | A token can create quotes, read and create recipients, create transfers and batch groups, and track transfers. Balance statements only for business accounts in the US, Canada, Australia, New Zealand, Singapore and Malaysia (P46). A token stays active until revoked. | Not applicable: cash balances only |
| Gemini API key, Auditor role | The Auditor role reads balances, order status, deposit and withdrawal history, deposit addresses, active orders, trade volume and past trades (P49) | A Gemini exchange account; keys are made in API Settings (P49) | Private endpoints: 600 requests each minute. Public endpoints: 120 requests each minute (P50). | Yes. Notional balances give a value in a selected currency, and the Auditor role can call that endpoint (P51). Public daily candles give a price history (P52). |
| Coinbase API key, `view` scope | `view` reads accounts, fills, orders, portfolios, products, candles and the ticker. `trade` places orders; `transfer` moves funds (P54). | A Coinbase account with API access turned on; a CDP Secret API key with the ECDSA algorithm (P53) | 10,000 requests each hour for each key (P55) | Yes. With `view`, the key reads product candles and the ticker (P54). |
| Interactive Brokers Flex Web Service | The service generates and returns Flex Query reports only (P57). It has no order endpoint in the pages read. | An IBKR account; the operator makes the token and the query IDs in Client Portal by hand (P57) | 1 request each second and 10 each minute for each token; 365 days at most in one request (P57). The token has an expiry time that the operator selects, and an optional IP address (P56). | Yes. The Open Positions section gives a close price and a value for each position (P58). |
| Etherscan API V2 | Read-only by design: balances, transfers, contracts | An Etherscan account and a key; one key for all chains (P18) | Free: 3 calls each second, 100,000 calls each day, free-tier chains only, no PRO endpoints (P16) | Partly. The free `ethprice` gives only the latest native-token price (P20). Daily native prices (`ethdailyprice`), token prices (`tokeninfo`) and the token holding list (`addresstokenbalance`) are PRO (P19). |
| ECB reference rates (MON-006) | Public files: CSV, XML and RSS for the latest rates and for time series (P60) | None is named on the page (P60) | About 16:00 CET each working day, except TARGET closing days (P60) | Not applicable: currency rates only. 29 currencies, HKD included. The EUR/RUB rate is suspended. |

- Wise: the current docs describe personal tokens for business accounts only. They list no balance or transaction read for a token (P46, P47).
- Wise: the docs give the statement limit by country, not by a PSD2 rule. Hong Kong is not in the list of countries (P46).
- Gemini: "The Auditor role is read-only and cannot be combined with other roles." (P49). A new key gets the Trader role by default.
- Coinbase: Ed25519 keys do not work with the Coinbase App APIs (P53). A key with `transfer` can send funds out of the account (P53).
- IBKR: Flex Queries belong to the user name that made them. Only a login to Client Portal makes the token and the query IDs (P57).
- Etherscan paid-only chains: BNB Smart Chain, Base, OP Mainnet, Avalanche C-Chain, Gnosis, HyperEVM, Robinhood Chain and Arc (P17). Ethereum, Polygon, Arbitrum One and Linea are on the free tier.
- ECB: "The reference rates are published for information purposes only." (P60). The page discourages their use for transactions.

### 3.5 Price sources

Tokens (crypto):

| Source | Account or key | Rate limit (docs) | Daily history on the free plan | EVM token by contract address | Terms (paraphrase) |
| --- | --- | --- | --- | --- | --- |
| CoinGecko Demo API | Needs an account and a Demo key (P6, P8). A keyless API also exists, with a shared limit for each IP address (P5). | 100 calls each minute; 10k calls each month (P5, P6) | 1 year of daily and hourly history (P6) | Yes: `/simple/token_price/{id}` (P4) | Attribution is required (P6, P7). The terms discourage caching, ask for a refresh at least each 24 hours, and forbid redistribution (P7). The Demo plan shows no commercial licence (P6). |
| DefiLlama coins API | No key and no account on `coins.llama.fi` (P14) | Free hosts have a limit; the docs give no number (P14) | `/chart`, `/prices/historical` and `/batchHistorical` give past prices. `/prices/first` gives the earliest record. The docs state no depth (P14). | Yes: `chain:address`, for example `ethereum:0x...`; also `coingecko:{id}` (P14) | Personal, non-commercial use. Republication needs permission. Programmatic access only through the official API (P15). |
| CoinPaprika free plan | No key and no account (P10) | 20,000 calls each month for each IP address; 2,000 assets (P10) | 1 year of daily prices (P10) | Not stated (P9) | Personal use only. Attribution is required on every plan (P10). |
| CoinCap API 3.0 free plan | Needs a key; sign-up (P11) | 500 credits each month; 5 requests each minute (P11) | Not stated for the free plan (P11) | Not stated (P11) | Personal-use licence. No copy or distribution without consent. No attribution rule (P12). |
| CoinDesk Data (former CryptoCompare) | The free API tier ended on 2026-05-21 (P13) | Not applicable | Not applicable | Not applicable | Accounts without a subscription have no API access (P13) |
| Etherscan (price endpoints) | Account and key (P18) | 3 calls each second; 100,000 each day (P16) | No. `ethdailyprice` is PRO (P19). | No. `tokeninfo` with `tokenPriceUSD` is PRO (P19, P20). | Free plan for personal and research use. Attribution "Powered by Etherscan.io APIs" when data is shown to others. Retention beyond a set period needs approval (P21). |

Stocks and funds:

| Source | Account or key | Rate limit (docs) | Daily history on the free plan | Markets and fund types | Terms (paraphrase) |
| --- | --- | --- | --- | --- | --- |
| Alpha Vantage | Free key through a form with an e-mail address (P23) | 25 requests each day (P23) | The latest 100 points only. Full history and the adjusted daily series are premium (P24). | Global stocks with exchange suffixes (for example `.LON`, `.DEX`), ETFs and mutual funds (P24) | Personal, non-commercial use (P25) |
| Twelve Data Basic | Account and key (P27) | 8 credits each minute; 800 each day (P26) | Not stated for stocks (P26) | US stocks and ETFs, forex, crypto. ETFs and mutual funds get market data without reference data (P26). | "Basic is not licensed for commercial use." (P26). Personal or internal use. |
| Finnhub free | Key on each request (P28) | 30 calls each second over all plans (P28). The free per-minute limit is not read (P30). | No: stock candles need premium access (P28). The current quote has no premium mark. | Not read (P30) | Personal plans. No redistribution without approval. Delete data when a subscription ends (P29). |
| Tiingo free | Free account and token (P32) | 50 requests each hour; 1,000 each day; 500 symbols each month; 1 GB each month (P31) | 30+ years of end-of-day prices (P31) | US and Chinese stocks, ETFs and mutual funds (P31) | Internal and personal use. No redistribution. Software where each user supplies a token and that does not distribute data needs no licence talk (P32). |
| Financial Modeling Prep Basic | Not verified | 250 calls each day (P33) | 5 years, end of day (P33) | Stock prices for a short list of symbols only. Mutual funds: no coverage (P33). | The page puts Basic under "Personal Use" (P33) |
| EODHD free | Registration (P35) | 20 calls each day; 20 each minute (P35) | 1 year of end-of-day prices (P35) | Stocks, ETFs, forex, crypto, indices (P35) | The page does not say if the free plan is personal only (P35) |
| Marketstack free | Sign-up (P36) | 100 requests each month (P36) | 1 year (P36) | Not stated for the free plan (P36) | Non-commercial use (P36) |
| Massive (former Polygon.io) Stocks Basic | Account and key (P37) | 5 calls each minute (P37) | 2 years, end of day (P37) | US exchanges (P37) | Personal, non-professional use. Redistribution and display to customers need a business plan (P37). |
| Stooq | Not read (P34) | Not read | Not read | Not read | Not read |
| Yahoo Finance | No official API on the Yahoo pages read (P40) | Not applicable | The CSV download of history needs a paid Gold subscription (P40) | Not applicable | Automated collection needs prior permission (P39). The developer API terms forbid income from the APIs without permission (P38). |

### 3.6 The source table of Section 4.7, checked

This table compares each row of the source table with the facts above. It changes no row.

| Source account | Method in the plan | What this pass found |
| --- | --- | --- |
| Wise | Read-only personal API token: balances and transactions | Different. The current docs describe personal tokens for business accounts only and list no balance read. Balance statements are for business accounts in six countries (Section 3.4). |
| HSBC HK | Statement upload: PDF; CSV if online banking gives it | PDF eStatements are confirmed. No public page names a download format (Section 3.3). |
| Revolut | Statement upload: PDF or Excel | Not verified: the help pages refused automatic reading (Section 3.3). |
| Bank of America | SimpleFIN Bridge, or CSV or QFX | "Bank of America" is listed on the Bridge search. Forum posts say that QFX ended (Not verified). |
| Chase | SimpleFIN Bridge, or CSV or QFX | "Chase Bank" is listed; the search does not show the card account type. PDF statements for up to 7 years. |
| Gemini credit card | Statement upload | The format is Not verified. "Gemini" is "Not yet supported" on the Bridge. |
| Gemini exchange | API key with the Auditor role only | Confirmed. A new key gets the Trader role by default (Section 3.4). |
| Coinbase | API key with the View permission only | Confirmed as the `view` scope of a CDP Secret API key (ECDSA). API access is off until the account holder turns it on (Section 3.4). |
| MetaMask | Public addresses with the Etherscan API (all EVM chains) | Different. The free tier covers selected chains only, and it gives no token holding list and no token price (Section 3.4). |
| Interactive Brokers | Flex Web Service: a token and Flex Query IDs | Confirmed. The token expires at a time that the operator selects. Open Positions give a close price (Section 3.4). |
| Robinhood | SimpleFIN Bridge, or statement upload | "Robinhood" is listed. The protocol has no holdings fields. PDF statements and a CSV activity report exist (Section 3.3). |
| Acorns | SimpleFIN Bridge, or statement upload | "Acorns" is listed. The statement format is Not verified. |

## 4. Competitors

Licences were read on 2026-12-05 with `gh api repos/OWNER/REPO/license`. "Title line" is the first line of the licence file.

| Product | Licence or terms | State (repository) | How it gets the data | File import | What Anima can learn |
| --- | --- | --- | --- | --- | --- |
| Actual Budget (actualbudget/actual) | SPDX `MIT`; GitHub name "MIT License"; the file `LICENSE.txt` has no title line, and its first line is "Copyright James Long" | Active; not archived; last push 2026-12-05 | Sync server folders `app-akahu`, `app-enablebanking`, `app-gocardless`, `app-pluggyai`, `app-simplefin`. The documents list Akahu (New Zealand), Enable Banking (Europe), GoCardless (Europe; "not accepting new accounts"), SimpleFIN Bridge (North America), Pluggy.ai (Brazil). The person brings their own provider credentials. | QIF, OFX, QFX, CSV, CAMT | One folder for each provider. The documents mark a provider that stopped new sign-ups. |
| Firefly III and its Data Importer (firefly-iii/firefly-iii, firefly-iii/data-importer) | SPDX `AGPL-3.0`; title line "GNU AFFERO GENERAL PUBLIC LICENSE" (both) | Both active; not archived; last push 2026-12-05 and 2026-12-04 | Importer service folders: `Akahu`, `EnableBanking`, `LunchFlow`, `Nordigen` (GoCardless), `SimpleFIN`, `Sophtron` | CSV, CAMT.052, CAMT.053 | The importer is a separate program from the ledger, for security and maintenance (readme). It runs once or on a schedule, from the command line or an API. |
| Maybe (maybe-finance/maybe) | SPDX `AGPL-3.0`; title line "GNU AFFERO GENERAL PUBLIC LICENSE" | Archived; last push 2025-07-24. The readme says that it is no longer maintained; the final release is v0.6.0. | Provider folder: `plaid` for accounts, `synth` for market data | CSV: transactions, trades, accounts, and a Mint export | An application with one paid aggregator. Archived. |
| Sure (we-promise/sure) | SPDX `AGPL-3.0`; title line "GNU AFFERO GENERAL PUBLIC LICENSE" | Active; not archived; last push 2026-12-05. Its description is "The personal finance app for everyone (by everyone)". | Provider files include `simplefin`, `plaid`, `enable_banking`, `truelayer`, `akahu`, `lunchflow`, `sophtron`, `snaptrade`, `wise`, `coinbase`, `etherscan`, `ibkr_flex`, `yahoo_finance`, `frankfurter` | Not read | Adapters exist for six sources of Section 4.7 (Wise, Coinbase, Etherscan, IBKR Flex, SimpleFIN, Plaid). It has a field for the SimpleFIN holdings payload. |
| Beancount and beangulp (beancount/beancount, beancount/beangulp) | SPDX `GPL-2.0`; title line "GNU GENERAL PUBLIC LICENSE" (both) | Both active; not archived; last push 2026-12-04 and 2026-10-18 | No bank sync | beangulp importers: `csv`, `csvbase`, `fileonly`. Examples: `csvbank`, `ofx`, `utrade`, `acme`, with a PDF statement and an OFX file in the example downloads. | One importer for each institution and file format, with tests, as in MON-012. A file-only importer keeps a document with no transactions. |
| hledger (hledgerorg/hledger; `simonmichael/hledger` sends a redirect to it) | SPDX `GPL-3.0`; title line "GNU GENERAL PUBLIC LICENSE" | Active; not archived; last push 2026-12-05 | No bank sync | Readers: journal, CSV with a rules file, timeclock, timedot | A rules file for each bank's CSV: a mapping that is data, not code |
| GnuCash (Gnucash/gnucash) | SPDX `NOASSERTION`; GitHub name "Other"; title line "This software is provided under a mutually-compatible set of licenses." | Active; not archived; default branch `stable`; last push 2026-12-04 | Folder `aqb` (AqBanking) | Folders `csv-imp`, `ofx`, `qif-imp`, and business imports | A desktop ledger with general file importers |
| Wealthfolio (wealthfolio/wealthfolio; `afadil/wealthfolio` sends a redirect to it) | SPDX `AGPL-3.0`; title line "GNU AFFERO GENERAL PUBLIC LICENSE" | Active; not archived; last push 2026-12-04 | No bank sync. "Wealthfolio Connect" is an optional paid subscription for brokerage sync; the readme calls it read-only. The upstream is not named. | CSV of investment activities | Investments first: holdings from activities, prices from market data providers |
| YNAB | Paid; a free trial | Not open source | The footer names Plaid. Direct import for some US, Canadian, UK and EU banks. | "File-Based Import" for other banks; no format named | — |
| Monarch | Paid | Not open source | The pricing page names no provider | Not named | — |
| Copilot Money | Paid | Not open source | The home page names no provider | Not named | — |

Price sources of open-source finance applications (second pass):

| Product | Licence or terms | How it gets the data | What Anima can learn |
| --- | --- | --- | --- |
| Ghostfolio | `AGPL-3.0`, "GNU AFFERO GENERAL PUBLIC LICENSE" (read 2026-12-05) | Data providers: Yahoo Finance (through the `yahoo-finance2` library), CoinGecko (optional Demo or Pro key), Alpha Vantage, EOD Historical Data, Financial Modeling Prep, Google Sheets, RapidAPI, manual entry and its own Ghostfolio provider (P41) | One provider for each asset, set in the asset profile. A manual provider covers assets that no feed prices. |
| Wealthfolio | `AGPL-3.0`, "GNU AFFERO GENERAL PUBLIC LICENSE" (read 2026-12-05) | Providers: Yahoo (through the `yahoo_finance_api` crate), Alpha Vantage, Finnhub, MarketData.app, Metal Price API, Börse Frankfurt, MOEX, AMFI, OpenFIGI, a US Treasury calculator and a custom scraper (P42) | A provider trait with rate limits and circuit breakers for each provider. A resolver maps one asset ID to each provider symbol. |
| Portfolio Performance | `EPL-1.0`, "Eclipse Public License - v 1.0" (read 2026-12-05) | Quote feeds: Yahoo Finance, CoinGecko, ECB, Alpha Vantage, Finnhub, Twelve Data, EODHD, Leeway, Binance, Kraken, Bitfinex, MEXC, a generic JSON feed, an HTML table feed, a manual feed and its own feed (P43) | A feed for each security. Generic JSON and HTML feeds cover a source with no adapter. The ECB feed gives currency rates. |
| Actual Budget | `MIT`; the file `LICENSE.txt` starts with a copyright line and has no title line (read 2026-12-05) | No price source. The docs say Actual does not support multi-currency (P44). | A budget app can work without holdings. Money needs prices only for investment and crypto accounts. |
| Firefly III | `AGPL-3.0`, "GNU AFFERO GENERAL PUBLIC LICENSE" (read 2026-12-05) | Currency exchange rates only. The code downloads one JSON file for each currency and ISO week from a host named in `config/cer.php`. The file also holds default rates (P45). | No security prices. A weekly rate file with built-in defaults keeps the app working when the download fails. |

## 5. Risks

- One upstream. SimpleFIN Bridge depends on MX for each connection. MX keeps the account and transaction data until the person deletes the connection.
- The Access URL holds Basic Auth credentials. Anyone with the URL can read the accounts until the person disables it.
- Request quota. More than about 24 requests each day can disable the Access Token. A sync run schedule that runs often can lose the source account.
- No holdings in the protocol. If the Bridge gives only a balance for Robinhood and Acorns, holdings for MON-015 come from statement uploads.
- Names, not account types. The search shows "Chase Bank", not "Chase credit card". Only a connection shows the real accounts, and this pass made no connection.
- Robinhood Gold Card and Robinhood Banking are "Not yet supported". The plan names only Robinhood investments.
- Free tiers can close. GoCardless disabled new sign-ups for Bank Account Data. Actual Budget and Firefly III still list it.
- Payment products. Teller, Finicity and MX also sell actions that move money. MON-001 permits read-only access only. This pass did not read whether their tokens can be limited to reading.
- Download formats change. Forum posts say that Bank of America stopped QFX downloads (Not verified). A parser for one format (MON-012) can stop working.
- Short windows on screen. HSBC HK shows 60 days of credit card history. A missed monthly upload leaves a gap.
- Pages that refuse automatic reading. Revolut, Gemini support, Acorns help, Firefly III documents and Mastercard returned HTTP 403. Their facts in this record are not verified.
- The plan source table says "Etherscan API (all EVM chains)". The free tier covers selected chains only. Base, BNB Smart Chain, OP Mainnet and Avalanche C-Chain are on paid plans only (P17).
- The free Etherscan tier has no token holding list (`addresstokenbalance` is PRO, P19). A sync run then needs token transfers or one balance call for each token contract.
- The plan source table says Wise gives balances and transactions through a read-only personal token. The current Wise docs describe business accounts only and list no balance read (P46, P47).
- Free tiers change without notice. The CoinDesk free tier ended on 2026-05-21 (P13). From 2026-11-03, Etherscan blocks requests at the daily limit (P16).
- Most free plans are for personal or non-commercial use (P10, P15, P21, P25, P26, P31, P36, P37). One shared key on a hosted hub can conflict with these terms. This record does not interpret the terms.
- CoinGecko discourages caching and asks for a refresh at least each 24 hours (P7). Etherscan limits retention (P21). A `price_day` history can conflict with these rules.
- Free history is short on several plans (P6, P10, P24, P35, P36, P37). Alpha Vantage gives 100 points and Massive 2 years. CoinGecko Demo, CoinPaprika, EODHD and Marketstack give 1 year.
- Yahoo forbids automated collection without permission (P39). Competitors that read Yahoo depend on unofficial libraries (P41, P42).
- A new Gemini key gets the Trader role by default (P49). A wrong role gives write access, against MON-001.
- An IBKR token expires at a time that the operator selects (P56). An expired token stops the sync run, and MON-009 then shows a stale value.
- The ECB publishes its rates for information only and discourages their use for transactions (P60). They include 29 currencies and no crypto. The EUR/RUB rate is suspended.

## 6. Open decisions

### OD-E3: Aggregator for the US accounts (BofA, Chase, Robinhood, Acorns)

- Answers:
  - The public search of SimpleFIN Bridge lists all four names: "Bank of America", "Chase Bank", "Robinhood" and "Acorns". The search needs no sign-in.
  - A private person can use the Bridge. It is paid. It is read-only by protocol. It gives accounts, balances and transactions.
  - The Bridge supports only US and Canadian institutions. HSBC HK and Revolut are not listed. This agrees with the row: statement uploads for those two.
  - Wise and Gemini are "Not yet supported" on the Bridge. The plan already gives them other methods.
  - The upstream is MX. The access rules are 24 requests or fewer each day and 90 days for each request.
  - Fallbacks: Chase gives PDF statements for up to 7 years. Robinhood gives PDF statements and CSV activity reports. The Bank of America and Acorns formats are Not verified.
  - Other aggregators for a private person: GoCardless stopped new sign-ups. Salt Edge needs company information. MX serves institutions. Teller development (100 enrollments) and the Plaid Trial (10 Items) give real data with an account; their coverage of the four was not read.
- Opens:
  - Does the "Chase Bank" entry include the Chase credit card account?
  - Does the "Robinhood" entry give holdings, or only a balance and cash transactions? The same question applies to Acorns.
  - Is the dependency on MX acceptable, given that MX keeps the data until the connection is deleted?
  - If the Bridge does not give holdings, do Robinhood and Acorns use the Bridge for balances and statement uploads for holdings?
  - Is a Teller development account or a Plaid Trial account an option under MON-011, as they need an account and identity checks?
  - The row and the work item OD-E3 state a yearly charge. Does that text agree with R-434 for this public repository?
- Enough to ask: Yes. The public search answers the coverage question by institution name for all four accounts. The account types and the holdings show only after a paid connection, which a research pass cannot make.

### OD-E10: Price source for holdings that the source does not price

- Answers:
  - IBKR, Coinbase and Gemini give prices (MON-015). The IBKR Open Positions section has a close price (P58). A Coinbase `view` key reads candles (P54). The Gemini Auditor role reads notional balances (P51), and Gemini candles are public (P52).
  - The free Etherscan tier gives no token price and no daily price history (P19, P20). MetaMask tokens need another price source.
  - The SimpleFIN protocol has no holdings fields (P62). A Robinhood or Acorns account can then show only a balance.
  - Free token sources by contract address: DefiLlama (no key, no account) and CoinGecko Demo (account, 1 year of daily history, attribution) (P6, P14).
  - Free stock and fund sources: Tiingo has the longest free history (30+ years) and covers ETFs and mutual funds (P31). The others give 100 points to 5 years, or a short symbol list (P24, P33, P35, P36, P37).
  - Yahoo Finance has no official API on its own pages (P40). Ghostfolio, Wealthfolio and Portfolio Performance still read Yahoo through unofficial libraries (P41, P42, P43).
  - Each competitor uses more than one price source, one for each asset or security (P41, P42, P43).
- Opens:
  - No free source in this pass prices EVM tokens by contract address and also stocks or funds by symbol. Does "one free price API" mean one for each asset class?
  - Which EVM chains do the operator's MetaMask addresses use? The free Etherscan tier does not cover BNB Smart Chain, Base, OP Mainnet or Avalanche C-Chain (P17).
  - If SimpleFIN gives Robinhood and Acorns only as a balance, does Money need a stock price source at all? Or do statement uploads give the holdings?
  - Does each operator supply a personal key, or does the hosted hub use one key for all operators? Most free plans read here are for personal or non-commercial use.
  - How many days of `price_day` does the first sync run fill? Several free plans give 1 year only.
  - Do the attribution rules and the caching rules (CoinGecko, Etherscan) fit a `price_day` table that keeps history?
- Enough to ask: Yes. The facts give candidates and access rules for tokens and for stocks or funds. The question needs the operator's chain list and the SimpleFIN holdings fact first.

## 7. Not verified

- SimpleFIN Bridge sends holdings for some accounts. Only the Sure repository (a field for a raw holdings payload) suggests this. No SimpleFIN page says it.
- The Bridge "Chase Bank" entry includes Chase credit cards. The search page shows names only.
- Teller is for US institutions only. The home page names no region.
- Plaid, Teller, Salt Edge, Enable Banking and TrueLayer coverage of the four US accounts, HSBC HK and Revolut. No public institution list of theirs was read.
- Enable Banking personal use is free. The changelog does not say.
- HSBC HK transaction history download formats. Search result text says that an HSBC HK FAQ asks which file formats a transaction history download has. The answer was not seen. A third-party page says CSV and later says no CSV.
- Revolut statement formats. Search result text says: PDF or Excel for each currency account; a crypto statement under Documents in the Crypto section; product statements as CSV. The Revolut help pages returned HTTP 403.
- Bank of America download formats. Forum posts (Quicken community, GnuCash mailing list, Infinite Kind) say that QFX ended in late 2025 and that CSV and QBO remain. No Bank of America page read in this pass names a format.
- Chase activity download formats. Third-party guides name CSV, QFX, QBO and QIF. One forum post says that Chase does not give OFX.
- Gemini credit card statement format. The support page returned HTTP 403.
- Acorns statement format. The help page returned HTTP 403.
- GoCardless stopped new sign-ups in mid-2026. A developer article gives its facts for July 2026. The GoCardless notice page gives no date.
- The upstream of Wealthfolio Connect and of YNAB direct import outside Plaid. The pages do not name them.
- The protocols that the GnuCash `aqb` folder supports. The folder name only was read.
- CoinGecko: the keyless API limit; whether the Demo plan permits commercial use (the Demo licence field is blank, P6).
- CoinPaprika and CoinCap: token lookup by contract address; CoinCap history depth on the free plan.
- CoinDesk: whether the end of the free tier (P13) covers the former CryptoCompare `min-api` endpoints. The post does not name them.
- DefiLlama: the free rate limit and the history depth.
- Finnhub: the free per-minute limit (P30 not read). A search summary gives 60 calls each minute.
- Twelve Data: the daily history depth for stocks on the Basic plan.
- Financial Modeling Prep: whether the Basic plan needs an account.
- EODHD: whether the free plan is for personal use only.
- Massive: whether Stocks Basic covers ETFs and mutual funds.
- Stooq: third-party pages say that downloads now need a key from a CAPTCHA page. The Stooq pages were not read (P34).
- Yahoo: the date when Yahoo closed its official finance API. Only third-party pages give it.
- Wise: whether a personal (non-business) account can make a token. Whether a token can read balances and transactions.
- Wise: the names of the access levels. Third-party pages name "read only" and "full access".
- Gemini: how far back the daily candles go.
- IBKR: the expiry times that the operator can select for a token. The close price comes from the Activity Statement reference (P58), not from a Flex Query field list.
- ECB: the first date of the time series. The page does not state it (P60). The Data Portal page did not load (P61).
