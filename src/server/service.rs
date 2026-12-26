use crate::protogen::connect::uk8s::v1::Uk8sService;
use buffa_types::google::protobuf::Empty;
use connectrpc::{Encodable, RequestContext, Response, ServiceRequest, ServiceResult};

struct Uk8sServiceImpl;

impl Uk8sService for Uk8sServiceImpl {
    async fn ping<'a>(
        &'a self,
        _ctx: RequestContext,
        _req: ServiceRequest<'_, Empty>,
    ) -> ServiceResult<impl Encodable<Empty> + Send + use<'a>> {
        Response::ok(Empty::default())
    }
}
