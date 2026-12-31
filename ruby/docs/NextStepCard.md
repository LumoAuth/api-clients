# LumoAuthApiClient::NextStepCard

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **key** | **String** | Stable name of the card. Use it to tell cards apart between calls. |  |
| **kind** | **String** |  |  |
| **title** | **String** |  |  |
| **body** | **String** |  |  |
| **cause** | **String** | Why LumoAuth refused the request. | [optional] |
| **fix** | **String** | What to change. | [optional] |
| **facts** | [**Array&lt;NextStepCardFactsInner&gt;**](NextStepCardFactsInner.md) |  |  |
| **action** | [**NextStepCardAction**](NextStepCardAction.md) |  | [optional] |
| **secondary_action** | [**NextStepCardSecondaryAction**](NextStepCardSecondaryAction.md) |  | [optional] |
| **docs_url** | **String** |  | [optional] |
| **subject** | [**NextStepCardSubject**](NextStepCardSubject.md) |  | [optional] |
| **at** | **Time** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::NextStepCard.new(
  key: null,
  kind: null,
  title: null,
  body: null,
  cause: null,
  fix: null,
  facts: null,
  action: null,
  secondary_action: null,
  docs_url: null,
  subject: null,
  at: null
)
```

