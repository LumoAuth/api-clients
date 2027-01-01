# CreateExternalUserIssuerResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | **object** | A registration: id, name, issuer, keySource (jwks, jwks_uri or metadata), jwks, jwksUri, audiences, authorizedParties, requiredClaims, agentIds, scopes, maxTokenAgeSeconds, tokenLifetimeSeconds, maxUsers, users (accounts created so far), displayClaim, enabled, createdAt, updatedAt. | [optional] 

## Example

```python
from lumoauth_api_client.models.create_external_user_issuer_response import CreateExternalUserIssuerResponse

# TODO update the JSON string below
json = "{}"
# create an instance of CreateExternalUserIssuerResponse from a JSON string
create_external_user_issuer_response_instance = CreateExternalUserIssuerResponse.from_json(json)
# print the JSON string representation of the object
print(CreateExternalUserIssuerResponse.to_json())

# convert the object into a dict
create_external_user_issuer_response_dict = create_external_user_issuer_response_instance.to_dict()
# create an instance of CreateExternalUserIssuerResponse from a dict
create_external_user_issuer_response_from_dict = CreateExternalUserIssuerResponse.from_dict(create_external_user_issuer_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


