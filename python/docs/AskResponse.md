# AskResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**allowed** | **bool** |  | [optional] 
**action** | **str** |  | [optional] 
**context** | **object** |  | [optional] 
**reason** | **str** |  | [optional] 
**decided_by** | **str** | Which check produced the answer. Always pdp for a user caller. limit: a limit rule of the organization refused a use that the capability check allowed. | [optional] 
**limit** | **object** | Only with decided_by limit: the rule (limit_id, rule, reason, action, scope, window, on_exceed, max_count, used_count, max_amount, used_amount, currency, window_ends_at). | [optional] 
**retry_after** | **int** | Only with decided_by limit: seconds until the window ends (also in the Retry-After header); null for a limit per task. | [optional] 
**needs_approval** | **bool** | Only with decided_by limit: the rule sends a use above the ceiling to a person. Ask for an approval. | [optional] 
**audit_id** | **str** |  | [optional] 
**action_id** | **str** | Agent callers: the id of the signed action record of this decision. Also sent as the Lumo-Action-Id response header. Send it back as action_id in the tool-call report. | [optional] 

## Example

```python
from lumoauth_api_client.models.ask_response import AskResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AskResponse from a JSON string
ask_response_instance = AskResponse.from_json(json)
# print the JSON string representation of the object
print(AskResponse.to_json())

# convert the object into a dict
ask_response_dict = ask_response_instance.to_dict()
# create an instance of AskResponse from a dict
ask_response_from_dict = AskResponse.from_dict(ask_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


