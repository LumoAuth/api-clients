# CreateApprovalRequestAuthorizationDetails

The action as facts. The approval card is built from this object, limit rules judge it and the redemption enforces it. Without it the request carries only the agent's own words (`reason`, `meta`).

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**type** | **str** | Required. The resource that the action is on. | [optional] 
**actions** | **List[str]** |  | [optional] 
**identifier** | **str** |  | [optional] 
**amount** | **str** | Decimal string, greater than zero, no more decimal places than the currency has. A JSON number is refused. | [optional] 
**currency** | **str** | ISO 4217 code in upper case. Required with amount. | [optional] 
**max_uses** | **int** | How often the approval may be redeemed. | [optional] [default to 1]
**call_sha256** | **str** | Digest of the exact call. The approval is then redeemable for that call only. | [optional] 

## Example

```python
from lumoauth_api_client.models.create_approval_request_authorization_details import CreateApprovalRequestAuthorizationDetails

# TODO update the JSON string below
json = "{}"
# create an instance of CreateApprovalRequestAuthorizationDetails from a JSON string
create_approval_request_authorization_details_instance = CreateApprovalRequestAuthorizationDetails.from_json(json)
# print the JSON string representation of the object
print(CreateApprovalRequestAuthorizationDetails.to_json())

# convert the object into a dict
create_approval_request_authorization_details_dict = create_approval_request_authorization_details_instance.to_dict()
# create an instance of CreateApprovalRequestAuthorizationDetails from a dict
create_approval_request_authorization_details_from_dict = CreateApprovalRequestAuthorizationDetails.from_dict(create_approval_request_authorization_details_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


