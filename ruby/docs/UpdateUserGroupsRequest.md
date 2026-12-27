# LumoAuthApiClient::UpdateUserGroupsRequest

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **groups** | **Array&lt;String&gt;** | The full list of group slugs. A slug that is no group of the organization refuses the request (400) and changes nothing. |  |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::UpdateUserGroupsRequest.new(
  groups: null
)
```

