# AskRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**action** | **str** | The action to authorize. | [optional] 
**context** | **object** | Optional resource/attribute context for the decision. | [optional] 
**amount** | **str** | What the call is worth, as a decimal string. Required for an action that has an amount limit. Used by limit rules only. | [optional] 
**currency** | **str** | ISO 4217 code of amount. | [optional] 
**on_behalf_of** | **str** | The user whom the agent acts for (id or email). Used by limit rules with the scope user. | [optional] 
**audit** | **str** | Which decisions go to the audit log. denials (default): refusals only. always: allowed decisions too (agent.capability_check_allowed), for a tool-call hook that wants every decision on record. | [optional] [default to 'denials']
**task_id** | **str** | Agent callers: the task that this question belongs to. Limit rules per task count by it, and it is kept on the action record, so the records of one task can be read together. A value of another form is refused with 400 invalid_request and field task_id. | [optional] 
**arguments_digest** | **str** | Agent callers: SHA-256 of the arguments of the call that the question is about. Only the digest is kept, on the action record. | [optional] 

## Example

```python
from lumoauth_api_client.models.ask_request import AskRequest

# TODO update the JSON string below
json = "{}"
# create an instance of AskRequest from a JSON string
ask_request_instance = AskRequest.from_json(json)
# print the JSON string representation of the object
print(AskRequest.to_json())

# convert the object into a dict
ask_request_dict = ask_request_instance.to_dict()
# create an instance of AskRequest from a dict
ask_request_from_dict = AskRequest.from_dict(ask_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


