# CreateApprovalResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**approval_token** | **str** |  | [optional] 
**status** | **str** |  | [optional] 
**expires_at** | **datetime** |  | [optional] 
**task_id** | **str** |  | [optional] 
**impact** | **str** |  | [optional] 
**delivery** | **List[str]** | Where the request went: &#x60;push&#x60; (the LumoAuth app), &#x60;slack&#x60;, &#x60;discord&#x60;, &#x60;inbox&#x60; (the owner&#39;s approvals inbox in the portal; only for a request without on_behalf_of). | [optional] 
**approval_url** | **str** | Only for a request without on_behalf_of: the page where the owner answers after signing in. The address carries no credential; show it to the person who runs the agent. | [optional] 

## Example

```python
from lumoauth_api_client.models.create_approval_response import CreateApprovalResponse

# TODO update the JSON string below
json = "{}"
# create an instance of CreateApprovalResponse from a JSON string
create_approval_response_instance = CreateApprovalResponse.from_json(json)
# print the JSON string representation of the object
print(CreateApprovalResponse.to_json())

# convert the object into a dict
create_approval_response_dict = create_approval_response_instance.to_dict()
# create an instance of CreateApprovalResponse from a dict
create_approval_response_from_dict = CreateApprovalResponse.from_dict(create_approval_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


