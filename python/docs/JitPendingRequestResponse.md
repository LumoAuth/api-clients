# JitPendingRequestResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**request_id** | **str** |  | [optional] 
**agent_id** | **str** |  | [optional] 
**agent_name** | **str** |  | [optional] 
**agent** | **object** |  | [optional] 
**task_id** | **str** |  | [optional] 
**authorization_details** | **object** |  | [optional] 
**justification** | **str** |  | [optional] 
**risk_level** | **str** |  | [optional] 
**on_behalf_of** | **str** |  | [optional] 
**delegation_consent_required** | **bool** |  | [optional] 
**your_consent_required** | **bool** |  | [optional] 
**can_decide** | **bool** | Whether an approve or deny by the caller would be accepted now. | [optional] 
**reason** | **str** | Why the caller cannot decide the request; null when &#x60;can_decide&#x60; is true. | [optional] 
**reason_description** | **str** |  | [optional] 
**requested_ttl** | **int** |  | [optional] 
**created_at** | **datetime** |  | [optional] 
**expires_at** | **datetime** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.jit_pending_request_response import JitPendingRequestResponse

# TODO update the JSON string below
json = "{}"
# create an instance of JitPendingRequestResponse from a JSON string
jit_pending_request_response_instance = JitPendingRequestResponse.from_json(json)
# print the JSON string representation of the object
print(JitPendingRequestResponse.to_json())

# convert the object into a dict
jit_pending_request_response_dict = jit_pending_request_response_instance.to_dict()
# create an instance of JitPendingRequestResponse from a dict
jit_pending_request_response_from_dict = JitPendingRequestResponse.from_dict(jit_pending_request_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


