# LumoAuthApiClient::UpdateUserRolesRequest

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **roles** | **Array&lt;String&gt;** | The full list of role slugs. A slug that is no role of the organization refuses the request (400) and changes nothing. |  |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::UpdateUserRolesRequest.new(
  roles: null
)
```

