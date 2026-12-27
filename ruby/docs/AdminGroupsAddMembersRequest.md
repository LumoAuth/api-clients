# LumoAuthApiClient::AdminGroupsAddMembersRequest

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **user_id** | **String** | One user (or use userIds). | [optional] |
| **user_ids** | **Array&lt;String&gt;** | Several users, by id or email. One that is no user of the organization refuses the request (400) and adds nobody. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminGroupsAddMembersRequest.new(
  user_id: null,
  user_ids: null
)
```

