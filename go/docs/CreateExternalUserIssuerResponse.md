# CreateExternalUserIssuerResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Data** | Pointer to **map[string]interface{}** | A registration: id, name, issuer, keySource (jwks, jwks_uri or metadata), jwks, jwksUri, audiences, authorizedParties, requiredClaims, agentIds, scopes, maxTokenAgeSeconds, tokenLifetimeSeconds, maxUsers, users (accounts created so far), displayClaim, enabled, createdAt, updatedAt. | [optional] 

## Methods

### NewCreateExternalUserIssuerResponse

`func NewCreateExternalUserIssuerResponse() *CreateExternalUserIssuerResponse`

NewCreateExternalUserIssuerResponse instantiates a new CreateExternalUserIssuerResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewCreateExternalUserIssuerResponseWithDefaults

`func NewCreateExternalUserIssuerResponseWithDefaults() *CreateExternalUserIssuerResponse`

NewCreateExternalUserIssuerResponseWithDefaults instantiates a new CreateExternalUserIssuerResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetData

`func (o *CreateExternalUserIssuerResponse) GetData() map[string]interface{}`

GetData returns the Data field if non-nil, zero value otherwise.

### GetDataOk

`func (o *CreateExternalUserIssuerResponse) GetDataOk() (*map[string]interface{}, bool)`

GetDataOk returns a tuple with the Data field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetData

`func (o *CreateExternalUserIssuerResponse) SetData(v map[string]interface{})`

SetData sets Data field to given value.

### HasData

`func (o *CreateExternalUserIssuerResponse) HasData() bool`

HasData returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


