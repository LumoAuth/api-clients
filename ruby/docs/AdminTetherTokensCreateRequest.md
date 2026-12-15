# LumoAuthApiClient::AdminTetherTokensCreateRequest

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **name** | **String** |  |  |
| **expires_in_days** | **Integer** |  | [optional][default to 30] |
| **max_uses** | **Integer** | How many computers can enroll with it. null: no limit. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminTetherTokensCreateRequest.new(
  name: Jamf,
  expires_in_days: null,
  max_uses: null
)
```

