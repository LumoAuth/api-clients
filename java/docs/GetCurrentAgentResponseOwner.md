

# GetCurrentAgentResponseOwner

Present when the principal is an agent: the user who is responsible for the agent, the one whom a request without on_behalf_of reaches. `null` when the agent has no owner in this organization. It holds the id only, never a name or an address.

## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**id** | **String** | The user id, as accepted in on_behalf_of. |  [optional] |



