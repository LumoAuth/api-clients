# CreateApprovalRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**task_id** | **str** | Agent task identifier (&lt;&#x3D;128 chars). | [optional] 
**reason** | **str** | Human-readable action description (&lt;&#x3D;480 chars). | [optional] 
**impact** | **str** | One of low, medium, high, critical. | [optional] 
**on_behalf_of** | **str** | Leave it out (or send null) to ask the agent&#39;s own owner: that form is on every plan, needs no delegation switch, always waits in the owner&#39;s approvals inbox in the portal, and counts against the plan&#39;s monthly agent approvals. A user id or email asks that user instead and needs \&quot;May act on behalf of users\&quot; on the agent, also when it names the owner. A request for the owner also goes to the owner&#39;s LumoAuth app and to the organization&#39;s Slack and Discord approval channels that have agent approvals switched on. | [optional] 
**expires_in** | **int** | Seconds the person has to answer (60-600, default 120). An integer outside the range is clamped. | [optional] [default to 120]
**authorization_details** | [**CreateApprovalRequestAuthorizationDetails**](CreateApprovalRequestAuthorizationDetails.md) |  | [optional] 
**meta** | [**CreateApprovalRequestMeta**](CreateApprovalRequestMeta.md) |  | [optional] 

## Example

```python
from lumoauth_api_client.models.create_approval_request import CreateApprovalRequest

# TODO update the JSON string below
json = "{}"
# create an instance of CreateApprovalRequest from a JSON string
create_approval_request_instance = CreateApprovalRequest.from_json(json)
# print the JSON string representation of the object
print(CreateApprovalRequest.to_json())

# convert the object into a dict
create_approval_request_dict = create_approval_request_instance.to_dict()
# create an instance of CreateApprovalRequest from a dict
create_approval_request_from_dict = CreateApprovalRequest.from_dict(create_approval_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


