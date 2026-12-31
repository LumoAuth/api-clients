# LumoAuthApiClient::NextStepCardSubject

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **type** | **String** | What the card is about: &#x60;application&#x60;, &#x60;mcp_server&#x60;, &#x60;agent&#x60;, &#x60;tether_device&#x60;, &#x60;api_key&#x60; or &#x60;path&#x60;. | [optional] |
| **id** | **String** |  | [optional] |
| **name** | **String** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::NextStepCardSubject.new(
  type: null,
  id: null,
  name: null
)
```

