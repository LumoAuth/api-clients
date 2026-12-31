# LumoAuthApiClient::GetNextStepsResponseData

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **main** | [**NextStepCard**](NextStepCard.md) |  | [optional] |
| **others** | [**Array&lt;NextStepCard&gt;**](NextStepCard.md) |  | [optional] |
| **generated_at** | **Time** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::GetNextStepsResponseData.new(
  main: null,
  others: null,
  generated_at: null
)
```

