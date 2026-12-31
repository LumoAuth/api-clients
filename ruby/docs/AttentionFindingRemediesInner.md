# LumoAuthApiClient::AttentionFindingRemediesInner

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **key** | **String** |  | [optional] |
| **label** | **String** |  | [optional] |
| **effect** | **String** |  | [optional] |
| **undo** | **String** |  | [optional] |
| **removes_access** | **Boolean** |  | [optional] |
| **api** | [**AttentionFindingRemediesInnerApi**](AttentionFindingRemediesInnerApi.md) |  | [optional] |
| **portal_url** | **String** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AttentionFindingRemediesInner.new(
  key: user.end_sessions,
  label: null,
  effect: null,
  undo: null,
  removes_access: null,
  api: null,
  portal_url: null
)
```

